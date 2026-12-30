use super::*;
use mcsv_common::{
    self as c,
    kit::{self, Call, Feature, Reply},
};
use pumpkin_plugin_api::register_plugin;

use pumpkin_plugin_api::{
    Context, Server,
    common::ClickType,
    events::{EventHandler, EventPriority, FromIntoEvent, InventoryClickEvent, InventoryCloseEvent, PlayerLeaveEvent},
    gui::Gui,
    player::Player,
    screens_wit::Screen,
    wit::pumpkin::plugin::server::CommandSender as Sender,
};
use std::collections::BTreeMap;
const NS: &str = "menus";
fn usable(p: &Player, b: &Button) -> bool {
    b.permission.is_empty() || p.has_permission(&b.permission)
}
fn screen(rows: u8) -> Screen {
    match rows {
        1 => Screen::Generic9x1,
        2 => Screen::Generic9x2,
        3 => Screen::Generic9x3,
        4 => Screen::Generic9x4,
        5 => Screen::Generic9x5,
        _ => Screen::Generic9x6,
    }
}
struct Session {
    seq: u64,
    menu: usize,
}
#[derive(Default)]
struct State {
    seq: u64,
    open: BTreeMap<String, Session>,
    pending: BTreeMap<String, Button>,
    last: BTreeMap<String, u64>,
}
struct Click(kit::Shared<State>);
struct Close(kit::Shared<State>);
struct Leave(kit::Shared<State>);
type Data<E> = <E as FromIntoEvent>::Data;
impl EventHandler<InventoryClickEvent> for Click {
    fn handle(&self, _: Server, mut e: Data<InventoryClickEvent>) -> Data<InventoryClickEvent> {
        if e.cancelled || e.window_type.is_none() {
            return e;
        }
        self.0.with(|live| {
            let id = c::game::key(&e.player);
            let st = &mut live.state;
            let Some(session) = st.open.get(&id) else { return };
            let Some(m) = live.cfg.menus.get(session.menu) else {
                return;
            };
            if e.window_type != Some(screen(m.rows)) {
                return;
            }
            let Some(stack) = e.clicked_item.as_ref() else { return };
            if c::game::string_data(stack, NS, "button") != Some(format!("{}:{}", session.seq, e.raw_slot)) {
                return;
            }
            e.cancelled = true;
            if !matches!(e.click_type, ClickType::Left | ClickType::Right)
                || !c::game::is_empty(&e.cursor)
                || c::awaiting_login(&e.player)
            {
                return;
            }
            let now = c::now_secs();
            if st.last.get(&id).is_some_and(|t| *t >= now) || st.pending.contains_key(&id) {
                return;
            }
            if let Some(b) = m
                .buttons
                .iter()
                .find(|b| i16::from(b.slot) == e.raw_slot && usable(&e.player, b))
            {
                st.last.insert(id.clone(), now);
                st.pending.insert(id, b.clone());
            }
        });
        e
    }
}
impl EventHandler<InventoryCloseEvent> for Close {
    fn handle(&self, _: Server, e: Data<InventoryCloseEvent>) -> Data<InventoryCloseEvent> {
        self.0.with(|live| {
            live.state.open.remove(&c::game::key(&e.player));
        });
        e
    }
}
impl EventHandler<PlayerLeaveEvent> for Leave {
    fn handle(&self, _: Server, e: Data<PlayerLeaveEvent>) -> Data<PlayerLeaveEvent> {
        self.0.with(|live| {
            let id = c::game::key(&e.player);
            live.state.open.remove(&id);
            live.state.pending.remove(&id);
            live.state.last.remove(&id);
        });
        e
    }
}
impl Feature for State {
    c::feature!(Config, "Menus", "menu", "menus");
    const TICKS: u64 = 2;
    fn validate(cfg: &Config) -> Result<(), String> {
        if !cfg.valid() {
            return Err("config.toml (menus / buttons / allowed-commands)".into());
        }
        Ok(())
    }
    fn open(_: &Config) -> Result<Self, String> {
        Ok(Self::default())
    }
    fn setup(ctx: &Context, shared: kit::Shared<Self>) -> Result<(), String> {
        ctx.register_event_handler(Click(shared.clone()), EventPriority::Normal, true)?;
        ctx.register_event_handler(Close(shared.clone()), EventPriority::Normal, false)?;
        ctx.register_event_handler(Leave(shared), EventPriority::Normal, false)?;
        Ok(())
    }
    fn reconfigure(&mut self, _: &Config) -> Result<(), String> {
        self.open.clear();
        self.pending.clear();
        Ok(())
    }
    fn command(&mut self, cfg: &Config, call: &Call<'_>, args: &[&str]) -> Reply {
        let th = call.th;
        let id = match args {
            [] => cfg.menus[0].id.as_str(),
            ["list"] => {
                return Ok(cfg
                    .menus
                    .iter()
                    .map(|m| format!("/menu {}", m.id))
                    .collect::<Vec<_>>()
                    .join(" · "));
            }
            [id] => *id,
            _ => return Err(call.usage("/menu [name]")),
        };
        let p = call.player()?;
        let (menu, m) = cfg
            .menus
            .iter()
            .enumerate()
            .find(|(_, m)| m.id == id)
            .ok_or_else(|| call.usage("/menu list"))?;
        self.seq = self.seq.wrapping_add(1);
        let gui = Gui::new(
            screen(m.rows),
            c::color(&format!("&8{}", translated(&m.title, &m.title_en, th))),
        );
        gui.set_allow_grab_items(false);
        gui.set_allow_put_items(false);
        let inv = gui.get_inventory();
        let mut visible = false;
        for b in m.buttons.iter().filter(|b| usable(p, b)) {
            let name = translated(&b.title, &b.title_en, th);
            let hint = if b.url.is_empty() {
                format!("&7/{}", b.command)
            } else {
                format!("&b{}", b.url.split('/').nth(2).unwrap_or_default())
            };
            let stack = c::game::button(&b.item, &format!("&e{name}"), &[hint]);
            stack.set_custom_data(NS, "button", &c::game::string_tree(&format!("{}:{}", self.seq, b.slot)));
            inv.set_item(u32::from(b.slot), Some(stack));
            visible = true
        }
        if !visible {
            return Err(kit::forbidden(th));
        }
        let key = c::game::key(p);
        self.pending.remove(&key);
        p.open_gui(gui);
        self.open.insert(key, Session { seq: self.seq, menu });
        Ok(String::new())
    }
    fn tick(&mut self, _: &Config, s: &Server, th: bool) {
        // Execute only a preconfigured action on a fresh player handle, after the inventory callback.
        for (id, b) in std::mem::take(&mut self.pending) {
            let Some(p) = c::game::online(s, &id)
                .filter(|p| !c::awaiting_login(p) && p.has_permission("menus:use") && usable(p, &b))
            else {
                continue;
            };
            if !b.url.is_empty() {
                let caption = translated(&b.title, &b.title_en, th);
                p.send_system_message(c::color(&format!("&b&n{caption}")).click_open_url(&b.url), false);
            } else {
                s.execute_command(&b.command, Sender::Player(p));
            }
        }
    }
}

register_plugin!(kit::App<State>);
