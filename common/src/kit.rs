//! Shared lifecycle for independently installed WASM components. No mutable state is
//! shared across plugins. Calls into other plugins can synchronously re-enter us.
use crate as c;
use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Server,
    command::{ArgumentType, Command, CommandError, CommandNode, CommandSender, ConsumedArgs, StringType},
    command_wit::CommandSenderType,
    commands::CommandHandler,
    permission::{Permission, PermissionDefault, PermissionLevel},
    permissions::{FS_READ_DATA, FS_WRITE_DATA},
    player::Player,
    scheduler::SchedulerExt,
};
use serde::{Serialize, de::DeserializeOwned};
use std::sync::{Arc, Mutex};

pub type Reply = Result<String, String>;
pub fn msg(th: bool, thai: &str, english: &str) -> String {
    if th { thai.into() } else { english.into() }
}
pub fn forbidden(th: bool) -> String {
    msg(th, "ไม่มีสิทธิ์ใช้คำสั่งนี้", "You do not have permission for this command.")
}

/// An identifier that can be repeated in text and commands. Never use a
/// player-supplied identifier as a path. Preserve Thai and other short names.
pub fn label(name: &str) -> bool {
    !name.is_empty()
        && name.chars().count() <= 32
        && name.chars().all(|ch| {
            ch.is_alphanumeric() || matches!(ch, '_'|'-'|'\u{0E31}'|'\u{0E34}'..='\u{0E3A}'|'\u{0E47}'..='\u{0E4E}')
        })
}
/// Text shown to other players must not introduce formatting, line breaks or directional controls.
pub fn plain_input(value: &str, limit: usize) -> bool {
    !value.trim().is_empty()
        && value.chars().count() <= limit
        && !value
            .chars()
            .any(|ch| ch.is_control() || matches!(ch, '&' | '§' | '\u{2028}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
}

/// HTTPS links for clickable chat messages. Require a DNS host without credentials.
pub fn valid_url(url: &str) -> bool {
    let Some(tail) = url.strip_prefix("https://") else {
        return false;
    };
    let domain = tail.split(['/', '?', '#']).next().unwrap_or_default();
    url.len() <= 300
        && url
            .bytes()
            .all(|ch| ch.is_ascii_graphic() && !matches!(ch, b'\\' | b'"' | b'<' | b'>' | 96))
        && domain.contains('.')
        && domain.split('.').all(|s| {
            !s.is_empty()
                && !s.starts_with('-')
                && !s.ends_with('-')
                && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
}

/// Use one resource per save. Never advance the in-memory state on a failed write.
pub fn commit<T: Serialize>(current: &mut T, next: T, file: &str, th: bool) -> Result<(), String> {
    if !c::save_json(file, &next) {
        return Err(c::save_error(th));
    }
    *current = next;
    Ok(())
}

pub fn active(server: &Server) -> impl Iterator<Item = Player> {
    server.get_all_players().into_iter().filter(|p| !c::awaiting_login(p))
}

pub struct Call<'a> {
    pub server: &'a Server,
    pub player: Option<Player>,
    pub admin: bool,
    pub console: bool,
    pub th: bool,
}
impl Call<'_> {
    pub fn require_admin(&self) -> Result<(), String> {
        if self.admin { Ok(()) } else { Err(forbidden(self.th)) }
    }
    pub fn player(&self) -> Result<&Player, String> {
        self.player
            .as_ref()
            .ok_or_else(|| msg(self.th, "ใช้คำสั่งนี้ในเกม", "Run this in game."))
    }
    pub fn target(&self, name: &str) -> Result<Player, String> {
        let missing = || msg(self.th, "ไม่พบผู้เล่นออนไลน์", "Player not online.");
        let target = active(self.server)
            .find(|p| p.get_name().eq_ignore_ascii_case(name))
            .ok_or_else(missing)?;
        if let Some(viewer) = &self.player {
            let id = target.get_id();
            if !viewer.can_see(target) {
                return Err(missing());
            }
            return self.server.get_player_by_uuid(id).ok_or_else(missing);
        }
        Ok(target)
    }
    pub fn usage(&self, line: &str) -> String {
        format!("{} &f{line}", if self.th { "วิธีใช้" } else { "Usage" })
    }
}

pub struct Live<T: Feature> {
    pub state: T,
    pub cfg: T::Config,
    pub th: bool,
}

pub struct Shared<T: Feature>(Arc<Mutex<Option<Live<T>>>>);
impl<T: Feature> Clone for Shared<T> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}
impl<T: Feature> Shared<T> {
    pub fn with<R>(&self, f: impl FnOnce(&mut Live<T>) -> R) -> Option<R> {
        self.0.try_lock().ok()?.as_mut().map(f)
    }
}

pub trait Feature: Send + Sized + 'static {
    type Config: Default + Serialize + DeserializeOwned + Send + 'static;
    const ID: &'static str;
    const NAME: &'static str;
    const DESCRIPTION: &'static str;
    const COMMANDS: &'static [&'static str];
    const TICKS: u64 = 0;
    const EXTRA_PERMISSIONS: &'static [&'static str] = &[];
    fn language(cfg: &Self::Config) -> &str;
    fn validate(_cfg: &Self::Config) -> Result<(), String> {
        Ok(())
    }
    fn open(cfg: &Self::Config) -> Result<Self, String>;
    fn setup(_ctx: &Context, _shared: Shared<Self>) -> Result<(), String> {
        Ok(())
    }
    fn reconfigure(&mut self, _cfg: &Self::Config) -> Result<(), String> {
        Ok(())
    }
    fn command(&mut self, cfg: &Self::Config, call: &Call<'_>, args: &[&str]) -> Reply;
    fn tick(&mut self, _cfg: &Self::Config, _server: &Server, _th: bool) {}
    fn close(&mut self) -> Result<(), String> {
        Ok(())
    }
    fn ipc(&self, _sender: &str, _msg: &[u8]) -> Result<Vec<u8>, String> {
        Err("unsupported".into())
    }
}

#[macro_export]
macro_rules! feature {
    ($cfg:ty, $name:literal, $($command:literal),+ $(,)?) => {
        type Config=$cfg;
        const NAME:&'static str=$name;
        const ID:&'static str=env!("CARGO_PKG_NAME");
        const DESCRIPTION:&'static str=env!("CARGO_PKG_DESCRIPTION");
        const COMMANDS:&'static [&'static str]=&[$($command),+];
        fn language(cfg:&Self::Config)->&str{&cfg.language}
    };
}

fn config<T: Feature>() -> Result<(T::Config, bool), String> {
    let cfg = c::try_config::<T::Config>("config.toml")?;
    let th = match T::language(&cfg).to_ascii_lowercase().as_str() {
        "th" => true,
        "en" => false,
        _ => return Err("config.toml (language = th / en)".into()),
    };
    T::validate(&cfg)?;
    Ok((cfg, th))
}

impl<T: Feature> Live<T> {
    fn run(&mut self, sender: &CommandSender, server: &Server, args: &[&str]) -> Reply {
        let kind = sender.get_command_sender_type();
        let console = matches!(kind, CommandSenderType::Console | CommandSenderType::Rcon);
        let player = if let CommandSenderType::Player(p) = kind {
            Some(p)
        } else {
            None
        };
        let th = self.th;
        if let Some(p) = &player {
            if c::awaiting_login(p) {
                return Err(msg(th, "เข้าสู่ระบบก่อน", "Sign in first."));
            }
            if !p.has_permission(&format!("{}:use", T::ID)) {
                return Err(forbidden(th));
            }
        }
        let admin = console
            || player
                .as_ref()
                .is_some_and(|p| p.has_permission(&format!("{}:admin", T::ID)));
        let call = Call {
            server,
            player,
            admin,
            console,
            th,
        };
        match args {
            ["version"] => Ok(format!("{} {}", T::NAME, env!("CARGO_PKG_VERSION"))),
            ["reload"] => {
                call.require_admin()?;
                let (cfg, th) = config::<T>().map_err(|e| c::reload_error(th, &e))?;
                self.state.reconfigure(&cfg).map_err(|e| c::reload_error(self.th, &e))?;
                self.cfg = cfg;
                self.th = th;
                Ok(msg(th, "&aโหลดการตั้งค่าใหม่แล้ว", "&aSettings reloaded."))
            }
            _ => self.state.command(&self.cfg, &call, args),
        }
    }
}
impl<T: Feature> CommandHandler for Shared<T> {
    fn handle(&self, sender: CommandSender, server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        let words = c::words(&args, "args");
        let parts = words.iter().map(String::as_str).collect::<Vec<_>>();
        let result = self
            .with(|live| live.run(&sender, &server, &parts))
            .unwrap_or_else(|| Err("Busy, try again.".into()));
        let (color, line, code) = match result {
            Ok(s) => ("&f", s, 1),
            Err(e) => ("&c", e, 0),
        };
        for part in line.lines() {
            c::reply(&sender, &format!("&8[&6{}&8]&r {color}{part}", T::NAME));
        }
        Ok(code)
    }
}

pub struct App<T: Feature>(Shared<T>);

impl<T: Feature> Plugin for App<T> {
    fn new() -> Self {
        Self(Shared(Arc::new(Mutex::new(None))))
    }
    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: T::ID.into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: vec!["MCSV".into()],
            description: T::DESCRIPTION.into(),
            dependencies: vec![],
            permissions: [FS_READ_DATA, FS_WRITE_DATA]
                .into_iter()
                .chain(T::EXTRA_PERMISSIONS.iter().copied())
                .map(str::to_owned)
                .collect(),
        }
    }
    fn on_load(&self, ctx: Context) -> Result<(), String> {
        c::init_data_dir(ctx.get_data_folder());
        let (cfg, th) = config::<T>()?;
        let state = T::open(&cfg)?;
        *self.0.0.lock().map_err(|_| "unavailable")? = Some(Live { state, cfg, th });
        for (node, default) in [
            ("use", PermissionDefault::Allow),
            ("admin", PermissionDefault::Op(PermissionLevel::Two)),
        ] {
            ctx.register_permission(&Permission {
                node: format!("{}:{node}", T::ID),
                description: format!("{} {node}", T::NAME),
                default,
                children: vec![],
            })?;
        }
        T::setup(&ctx, self.0.clone())?;
        let names = T::COMMANDS.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>();
        let cmd = Command::new(&names, T::NAME)
            .execute(self.0.clone())
            .then(CommandNode::argument("args", &ArgumentType::String(StringType::Greedy)).execute(self.0.clone()));
        ctx.register_command(cmd, &format!("{}:use", T::ID));
        if T::TICKS != 0 {
            let shared = self.0.clone();
            ctx.schedule_repeating_task(T::TICKS, T::TICKS, move |server| {
                shared.with(|live| live.state.tick(&live.cfg, &server, live.th));
            });
        }
        c::mark_running(env!("CARGO_PKG_VERSION"));
        Ok(())
    }
    fn on_unload(&self, _ctx: Context) -> Result<(), String> {
        c::mark_stopped();
        let mut guard = self.0.0.lock().map_err(|_| "unavailable")?;
        if let Some(mut live) = guard.take() {
            live.state.close()?
        }
        Ok(())
    }
    fn handle_ipc_message(&self, sender: String, msg: Vec<u8>) -> Result<Vec<u8>, String> {
        self.0.with(|live| live.state.ipc(&sender, &msg)).ok_or("busy")?
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_short_single_tokens() {
        assert!(label("บ้านริมป่า-2") && label("house_1"));
        for v in ["", "a b", "../place", "&cbad", "123456789012345678901234567890123"] {
            assert!(!label(v))
        }
    }
    #[test]
    fn messages_cannot_forge_extra_lines_or_formatting() {
        assert!(plain_input("สวัสดี Player", 24));
        for v in ["\n", "x\ry", "a§4b", "&lHi", "\u{202e}txt", "  "] {
            assert!(!plain_input(v, 32))
        }
        assert!(!plain_input("long", 3));
    }
}
