<p align="center">
  <a href="https://pk-plugin.mcsv.me/"><img src="site/og.jpg" alt="Pumpkin Plugins, 52 free Rust plugins for PumpkinMC. A glowing pumpkin house on a floating island." width="900"></a>
</p>

<h1 align="center">MCSV Pumpkin plugins</h1>

<p align="center">
  Fifty-two plugins for <a href="https://github.com/Pumpkin-MC/Pumpkin">Pumpkin</a>, the Minecraft Java server written in Rust.
</p>

<p align="center">
  <a href="https://github.com/artmasster/pumpkin-plugins/releases/latest"><img alt="Download the latest release" src="https://img.shields.io/github/v/release/artmasster/pumpkin-plugins?style=for-the-badge&label=Download&color=f97316"></a>
  &nbsp;
  <a href="https://pk-plugin.mcsv.me/"><img alt="Browse the plugins at pk-plugin.mcsv.me" src="https://img.shields.io/badge/Browse-pk--plugin.mcsv.me-1f2937?style=for-the-badge"></a>
</p>

<p align="center">
  <img alt="Pumpkin 0.2.2" src="https://img.shields.io/badge/Pumpkin-0.2.2-f97316">
  <img alt="Minecraft 26.3" src="https://img.shields.io/badge/Minecraft-26.3-62b47a">
  <img alt="Rust and WASM" src="https://img.shields.io/badge/Rust-WASM-dea584">
  <img alt="MIT license" src="https://img.shields.io/badge/License-MIT-blue">
  <a href="https://mcsv.me"><img alt="Made by MCSV" src="https://img.shields.io/badge/Made%20by-MCSV-f472b6"></a>
</p>

<p align="center">
  <b>English</b> · <a href="docs/README.th.md">ไทย</a> · <a href="docs/README.zh-CN.md">简体中文</a> · <a href="docs/README.ja.md">日本語</a>
</p>

---

Paper and Spigot `.jar` plugins do not run on Pumpkin, so each plugin here covers the job of a plugin that server owners already know, with the same commands where that makes sense. All of them are written from scratch in Rust for Pumpkin's plugin API; none contains code from the plugin it stands in for.

They are made by [MCSV](https://mcsv.me), a game server host, and run on its Pumpkin servers. Everything here also works on a Pumpkin server you run yourself.

> **Status:** pre-1.0, like Pumpkin itself. Built and tested against Pumpkin `0.2.2+26.3-26.60` (Minecraft 26.3). Every release passes unit tests, a headless test bot and a console test on the real server binary. Testing with real game clients has been limited so far, so expect rough edges and please report them.

## Website

**[pk-plugin.mcsv.me](https://pk-plugin.mcsv.me/)** is available in English and Thai. Search by plugin name, an old Paper `.jar` filename or a command. Save plugins in your browser, copy the `pumpkin.toml` permissions for your selection, share a direct link or download individual files and the complete ZIP.

## Plugins

| | Plugin | Stands in for | What it does | Main commands |
|---|---|---|---|---|
| <img src="site/img/basics.webp" alt="" width="40"> | `basics` | CMI / EssentialsX | Homes, warps, spawn, tpa, random teleport, ranks, chat, mail, kits, AFK, economy and selling, moderation (mute, tempban, warn, jail, freeze, vanish) | `/home` `/warp` `/spawn` `/tpa` `/rtp` `/kit` `/rank` `/balance` `/pay` · `/basics` lists all |
| <img src="site/img/perms.webp" alt="" width="40"> | `perms` | LuckPerms | Groups, inheritance, weight, tracks, prefix and suffix, temporary and per-world permissions, wildcards, with the `/lp` syntax | `/lp user …` `/lp group …` `/lp creategroup` `/lp editor` |
| <img src="site/img/login.webp" alt="" width="40"> | `login` | AuthMe | Register and log in with a password on offline-mode servers; imports AuthMe hashes | `/register` `/login` `/changepassword` · admin `/auth` |
| <img src="site/img/claims.webp" alt="" width="40"> | `claims` | GriefPrevention | Claim land with a golden shovel, three trust levels, claim blocks | `/claim` `/trust` `/untrust` `/claimslist` `/abandonclaim` |
| <img src="site/img/blocklog.webp" alt="" width="40"> | `blocklog` | CoreProtect | Logs blocks, containers, chat and commands; inspector, lookup, rollback, restore, undo | `/co inspect` `/co lookup` `/co rollback u:name t:1h r:20` |
| <img src="site/img/scripts.webp" alt="" width="40"> | `scripts` | Skript | A script language with Skript-style syntax: commands, events, variables, loops, functions, chest menus | `/sk reload` `/sk list` `/sk enable` `/sk disable` |
| <img src="site/img/discordlink.webp" alt="" width="40"> | `discordlink` | DiscordSRV | Game chat to a Discord channel and back, through a webhook or a bot token | `/discord` · admin `/discordlink status` |
| <img src="site/img/tablist.webp" alt="" width="40"> | `tablist` | TAB | Animated header and footer, prefix and order by group in the tab list and above heads, sidebar | `/tablist reload` |
| <img src="site/img/worldtools.webp" alt="" width="40"> | `worldtools` | WorldEdit | Select with a wooden axe, set, replace, walls, cylinders, spheres, copy, paste, schematics, brushes, undo | `//wand` `//set` `//replace` `//copy` `//paste` `//undo` |
| <img src="site/img/monitor.webp" alt="" width="40"> | `monitor` | spark | TPS history, time per tick, ping, entity counts, slow tick reports | `/tps` `/spark health` `/spark entities` |
| <img src="site/img/cleaner.webp" alt="" width="40"> | `cleaner` | ClearLag | Clears dropped items on a schedule with a warning, limits mobs per chunk | `/cleaner now` `/cleaner check` (`/lagg`) |
| <img src="site/img/motd.webp" alt="" width="40"> | `motd` | MiniMOTD / Maintenance | Rotating server list messages and a maintenance mode | `/maintenance on [30m]` `/maintenance off` |
| <img src="site/img/worldmap.webp" alt="" width="40"> | `worldmap` | BlueMap / squaremap | A top-down 2D map drawn as players explore, served as a live web map by the plugin itself, or exported as one HTML file | `/worldmap render` `/worldmap web <port>` `/worldmap export` |
| <img src="site/img/resourcepack.webp" alt="" width="40"> | `resourcepack` | Resource Pack Downloader / ForcePack | Sends resource packs on join, several packs, per world, optional enforcement, computes the SHA-1 itself | `/rp` `/rp list` `/rp send` |
| <img src="site/img/skins.webp" alt="" width="40"> | `skins` | SkinsRestorer | Skins on offline-mode servers, from a Mojang account name or an image link | `/skin <account>` `/skin url <link>` `/skin clear` |
| <img src="site/img/placeholders.webp" alt="" width="40"> | `placeholders` | PlaceholderAPI | `%player_name%` style placeholders for the other plugins, including values they provide | `/papi parse` `/papi list` |
| <img src="site/img/imagemap.webp" alt="" width="40"> | `imagemap` | ImageOnMap | Turns an image link into a map or a poster of several maps | `/tomap <link> [2x2]` `/imagemap list` |
| <img src="site/img/customitems.webp" alt="" width="40"> | `customitems` | Oraxen / ItemsAdder / Nexo | Items with their own look from a few lines of config and a picture: builds and sends the resource pack itself, a crafting window, glyphs that can be typed into any text | `/craft` · admin `/customitems` `/customitems give` `/customitems reload` |
| <img src="site/img/models.webp" alt="" width="40"> | `models` | ModelEngine | Animated models made in Blockbench (`.bbmodel`): standing in the world, on a creature or worn by a player, with the resource pack built and sent by the plugin and a message interface for other plugins | `/models place` `/models attach` `/models play` `/models list` |
| <img src="site/img/mobs.webp" alt="" width="40"> | `mobs` | MythicMobs | Custom mobs from a few lines of config: their own health, damage, speed and size, behaviour, equipment, skills that happen on a timer or when hurt, drops, boss bars and spawners; they wear a model when Models is installed | `/mobs spawn` `/mobs spawner add` `/mobs list` `/mobs near` |
| <img src="site/img/regions.webp" alt="" width="40"> | `regions` | WorldGuard | Admin regions (boxes, plus `__global__` per world) with flags: build, interact, pvp, mob damage and spawning, explosions, fire spread, entry, item drop, fall damage, invincible, hunger, greeting and farewell; priority, members and owners | `/rg pos1` `/rg pos2` `/rg define` `/rg flag` `/rg addmember` `/rg list` |
| <img src="site/img/chatguard.webp" alt="" width="40"> | `chatguard` | ChatControl | Thai and English swearing, seen through spaces, dots, repeated letters, digits for letters and Thai tone marks, censored or blocked; IP and domain ads (except `allowed-domains`), fast, repeated and shouted messages, signs, punishment after a number of strikes | `/chatguard test <text>` `/chatguard reload` |
| <img src="site/img/npcs.webp" alt="" width="40"> | `npcs` | Citizens | NPCs that are creatures of the game (no AI, cannot be hurt, silent) or wear a Models model; they face players, walk a path, and on a right click show a message, run a command, open a dialog, offer a quest or teleport. Dialogs are chat lines with buttons | `/npc create` `/npc select` `/npc action` `/npc dialog` `/npc path` `/npc list` |
| <img src="site/img/furniture.webp" alt="" width="40"> | `furniture` | ItemsAdder / Nexo furniture | Furniture placed from an item (of CustomItems or of the game), facing the player in 4, 8 or 16 directions; seats, solid pieces, hit to pick it up; respects Claims | `/furniture give` `/furniture list` `/furniture info` `/furniture reload` |
| <img src="site/img/cosmetics.webp" alt="" width="40"> | `cosmetics` | HMCCosmetics | A wardrobe of hats, back items and floating things (on a lead or not), made from Models models or item models such as CustomItems items; hats sit in the real helmet slot and give way to armour. Needs Models | `/cosmetics` (`/wardrobe`) `/cosmetics wear` `/cosmetics remove` |
| <img src="site/img/crops.webp" alt="" width="40"> | `crops` | CustomCrops | Custom crops: plant a seed on farmland and it grows through stages over time (only when watered, if you like); bone meal, harvest, replant; uses CustomItems items and Models models when they are installed | `/crops list` `/crops info` `/crops near` `/crops reload` |
| <img src="site/img/jobs.webp" alt="" width="40"> | `jobs` | Jobs Reborn | Jobs that pay money (through Basics) and xp for breaking, placing, killing, fishing, crafting, smelting, eating and taming, with more pay per level, paid out every few seconds | `/jobs` `/jobs join` `/jobs leave` `/jobs stats` `/jobs top` |
| <img src="site/img/quests.webp" alt="" width="40"> | `quests` | Quests / BetonQuest | Quests with goals (the actions Jobs counts, talking to an NPC, bringing items), rewards in items, money or commands, requirements, cooldowns or repeats; taken from a window or an NPC | `/quests` `/quests accept` `/quests abandon` `/quests list` |
| <img src="site/img/skills.webp" alt="" width="40"> | `skills` | mcMMO / AuraSkills | Skills that level up from actions, with double drops into the inventory and extra damage per level, a leaderboard and total power | `/skills` `/skills stats` `/skills top` |
| <img src="site/img/clans.webp" alt="" width="40"> | `clans` | SimpleClans | Clans with tags and ranks (leader, officer, member), invites by a chat button, clan chat, a clan home, no friendly fire, `%clans_tag%` | `/clan create` `/clan invite` `/clan home` `/cc` `/clan list` |
| <img src="site/img/market.webp" alt="" width="40"> | `market` | AuctionHouse | Players sell the item in hand and buy through a confirm window; sellers are paid minus `sales-tax`, an optional `listing-fee`, expired items go back to a box | `/market` `/market sell <price>` `/market mine` `/market box` (`/ah`) |
| <img src="site/img/crates.webp" alt="" width="40"> | `crates` | CrazyCrates | Crate blocks opened with keys: a window that spins and stops on a weighted prize, a left-click preview with the odds, floating labels, a model with an opening animation | `/crates set` `/crates key` `/crates preview` `/crates list` |
| <img src="site/img/rewards.webp" alt="" width="40"> | `rewards` | DailyRewards / PlaytimeRewards | Daily rewards with a streak (miss a day and it starts over), playtime rewards, a reminder with a claim button on join, days counted in your `utc-offset` | `/daily` `/daily claim` `/daily playtime` |
| <img src="site/img/pets.webp" alt="" width="40"> | `pets` | MyPet | Pets that follow you (and warp when far), cannot be hurt, can be ridden with the keys the player presses, take a name and can wear a Models model | `/pets` `/pets call` `/pets dismiss` `/pets name` |
| <img src="site/img/graves.webp" alt="" width="40"> | `graves` | GravesX | On death the 36 slots, armour and off hand go into a grave at the spot; the owner gets everything back in the same slots, others may open it after `public-minutes`, it goes after `expire-minutes` | `/graves` `/graves list all` `/graves tp` |
| <img src="site/img/veinminer.webp" alt="" width="40"> | `veinminer` | VeinMiner / TreeCapitator | Crouch to mine a whole vein or fell a whole tree with the right tool, up to `max-blocks`; drops go into the inventory, the tool wears per block and stops before it breaks; claimed land is skipped | `/veinminer` (on or off for yourself) |
| <img src="site/img/waypoints.webp" alt="" width="40"> | `waypoints` | SetWaypoints | Save private locations, follow a direction and distance indicator or invite a friend to copy a point. | `/wp set <name>` `/wp list` `/wp show <name>` `/wp track <name>` |
| <img src="site/img/playerwarps.webp" alt="" width="40"> | `playerwarps` | PlayerWarps | Let players publish their own destinations, keep favourites and visit a checked landing spot. | `/pw set <name>` `/pw list` `/pw visit <name>` `/pw mine` |
| <img src="site/img/portals.webp" alt="" width="40"> | `portals` | AdvancedPortals | Build walk-through gates with checked exits and a delay to prevent teleport loops. | `/portal list` `/portal info <name>` `/portal pos1` `/portal pos2` |
| <img src="site/img/parkour.webp" alt="" width="40"> | `parkour` | Parkour | Build timed courses with ordered checkpoints, personal bests and a leaderboard for each course. | `/parkour list` `/parkour info <name>` `/parkour start <name>` `/parkour stop` |
| <img src="site/img/sleepvote.webp" alt="" width="40"> | `sleepvote` | Harbor/BetterSleeping | Vote to skip night or clear bad weather. Only eligible non-spectators in the overworld count. | `/sleepvote status` `/sleepvote night` `/sleepvote clear` `/sleepvote cancel` |
| <img src="site/img/polls.webp" alt="" width="40"> | `polls` | ServerPolls | Run timed multiple-choice polls. Each player gets one ballot. Totals appear after the poll closes. | `/poll create 60 Next map? \| Forest \| Beach` `/poll status` `/poll vote 1` `/poll results` |
| <img src="site/img/reports.webp" alt="" width="40"> | `reports` | AdvancedReports | Send reports to staff and track your own tickets. Staff can take, resolve and review cases. | `/report <player> <reason>` `/report mine` `/reports list` `/reports take <id>` |
| <img src="site/img/chatgames.webp" alt="" width="40"> | `chatgames` | ChatGames | Host maths and word games in chat. The first correct answer wins a point on the persistent scoreboard. | `/chatgame status` `/chatgame answer <answer>` `/chatgame top` `/chatgame start math` |
| <img src="site/img/leaderboards.webp" alt="" width="40"> | `leaderboards` | ajLeaderboards | Rank players by play time, mob and player kills, deaths, jumps and distance walked. | `/lb list` `/lb me` `/lb player <name>` `/lb top time` |
| <img src="site/img/menus.webp" alt="" width="40"> | `menus` | DeluxeMenus | Design inventory menus with clickable HTTPS links and shortcuts that run with the clicking player’s permissions. | `/menu` `/menu list` `/menu <name>` `/menu reload` |
| <img src="site/img/pvpcontrol.webp" alt="" width="40"> | `pvpcontrol` | PvPManager | Require both players to opt into direct PvP hits. Lock changes while they are in combat. | `/pvp status` `/pvp on` `/pvp off` `/pvp status <player>` |
| <img src="site/img/trade.webp" alt="" width="40"> | `trade` | TradeSystem | Swap held stacks with a nearby player. Both players preview and confirm the deal. A changed offer cancels it. | `/trade <player>` `/trade accept` `/trade status` `/trade confirm <id>` |
| <img src="site/img/vaults.webp" alt="" width="40"> | `vaults` | PlayerVaultsX | Store whole stacks in a personal vault with 27 slots by default. Withdraw by slot number. | `/vault deposit` `/pv list` `/pv deposit <slot>` `/pv withdraw <slot>` |
| <img src="site/img/redeem.webp" alt="" width="40"> | `redeem` | RedeemCodes | Run reward campaigns with expiry dates, global limits and per-player quotas. Award points or optional Basics money. | `/redeem <code>` `/redeem status` `/redeem claim` `/redeem reload` |
| <img src="site/img/voting.webp" alt="" width="40"> | `voting` | VotingPlugin/NuVotifier | Share voting links, count votes confirmed by NuVotifier v2 or the console, and track rankings and rewards. | `/vote list` `/vote status` `/vote top` `/vote claim` |
| <img src="site/img/pregen.webp" alt="" width="40"> | `pregen` | Chunky | Pre-generates the world; pause, continue, and resume after a restart | `/pregen start` `/pregen pause` `/pregen continue` (`/chunky`) |

Names such as LuckPerms, WorldEdit or CoreProtect belong to their own projects. They are named here only to say which job each plugin does. These plugins are not affiliated with or endorsed by those projects.

## Download

**[Download from the latest release](https://github.com/artmasster/pumpkin-plugins/releases/latest)**: one file per plugin, or all of them in one zip with a `pumpkin.toml.example` and `SHA256SUMS`. Release files are built with the Perms web editor off (see below). Each plugin also has its own download button on [pk-plugin.mcsv.me](https://pk-plugin.mcsv.me/).

## Install

Fifty-one plugins are WASM components (`<id>.wasm`) and run in Pumpkin's sandbox. `pregen` is a native library (`libpregen.so`, Linux x86-64) because Pumpkin's WASM API cannot load or generate chunks.

1. Put the file in the server's `plugins/` folder.
2. A WASM plugin needs its sandbox permissions granted in `pumpkin.toml`, or the server asks on the console at every start:

   ```toml
   [plugins.overrides.basics]
   allowed_permissions = ["fs.read.data", "fs.write.data"]
   ```

   Every WASM plugin needs `fs.read.data` and `fs.write.data`. On top of that:

   | Plugins | Extra permissions | Why |
   |---|---|---|
   | `perms`, `discordlink`, `resourcepack`, `skins`, `imagemap` | `http.outbound`, `network.dns` | Web editor, Discord, pack hashes, Mojang skins, image downloads |
   | `worldmap`, `customitems`, `models` | `network.tcp.bind` | The built-in web map, and the resource pack download of CustomItems and Models. Without it the plugin is not loaded at all |
   | `voting` | `network.tcp.bind` | Receive NuVotifier v2 votes after you configure a site and an additional TCP port. The listener is off by default. |

3. Restart the server. The console prints `Loaded <id> (<version>)` for each plugin.

Each plugin keeps its settings and data in `plugins/data/<id>/` and writes a `config.toml` there on first start. Messages are Thai by default; set `language = "en"` in a plugin's `config.toml` for English.

The native `pregen` build links one exact Pumpkin release. Use the build made for the Pumpkin tag you run, or build it yourself after changing the tag in `Cargo.toml`. WASM plugins keep loading on newer Pumpkin releases.

## Upgrading to 0.12.0

[Using the 15 new plugins](docs/guide-0.12.md) covers setup, permissions, recovery and limits. Vaults stores items in world player data. Voting and Redeem start with payouts disabled.

Back up world player data, `plugins/data/` and `pumpkin.toml` before updating. Replace the files for the plugins you use, keeping Basics, Market, Jobs and the other plugins that use shared items or balances on the same release. Copy only the required permission entries from `pumpkin.toml.example` into your existing file.

An invalid TOML file leaves the current settings active on reload. Correct the file and repeat the reload command. If Login, Claims, Regions or Motd reports unreadable saved data, restore that file from a known good backup, then use `/auth reload`, `/claims reload`, `/rg reload` or `/maintenance reload` respectively. Deleting saved data can reset accounts or land protection.

## Things to know

- **Argument tab-completion is off.** On Pumpkin 0.2.2 a WASM plugin's command suggestions crash the server when the console is a terminal, so these plugins register none.
- **Join and quit messages are left alone**, and the server list keeps real player counts. Tools that read `X joined the game` or the ping response keep working.
- **Perms web editor.** `/lp editor` needs an editor service. A plain build has none and says so; the `/lp` commands do everything the editor does. Set `editor-url` in `plugins/data/perms/config.toml` to use a service of your own: the plugin sends `POST <url>/api/perms-editor` with the JSON session and expects `{"code": "…"}`, then `GET <url>/api/perms-editor/<code>` returns what was stored. MCSV runs such a service for the servers it hosts.
- **CustomItems.** Describe items in `plugins/data/customitems/items/*.toml`, put pictures in `textures/` and any other pack files in `pack/`; `/customitems reload` builds `pack.zip`. Players get it when the plugin knows where it is: set `pack.url` to a link you host it at, or `pack.port` and `pack.host` to let the plugin serve it. Recipes are made in the plugin's own window (`/craft`), from items of the game and from other custom items: a crafting table cannot give a custom item on Pumpkin 0.2.2, which keeps only the kind and the number of a recipe's result. The items look as intended in Java clients only; blocks and furniture are not in yet.
- **Models.** Put Blockbench projects (`.bbmodel`, pictures saved inside the file) into `plugins/data/models/models/` and run `/models reload`; the first start writes an example to try with `/models place example`. Every group of cubes becomes one item display; animations named `idle`, `walk`, `hurt` and `death` start by themselves, a group named `h_...` follows where a creature looks, `tag_...` is where a name stands, and a cube named `hitbox` is what can be clicked. A cube turned in a way the game's model files cannot hold becomes a part of its own; meshes are left out. Players get the pack the same way as with CustomItems (`pack.url`, or `pack.port` and `pack.host`), as a second pack. A model on a creature placed by command lasts until the creature unloads; other plugins ask for models with JSON messages (the table is above `fn ipc` in `models/src/plugin.rs`). One moved bone costs the server about 6 microseconds; `update-interval`, `far-distance` and `max-updates-per-tick` in `config.toml` bound it.
- **Mobs.** Describe mobs in `plugins/data/mobs/mobs/*.toml` (the first start writes examples): the creature of the game each one is, its numbers, `ai` to replace its behaviour, `hostile`, `equipment`, `drops`, a `model` of the Models plugin, and `skills` with `on` (`spawn`, `hurt`, `death`, `timer <seconds>`, `health <percent>`) and a list of things to `do` (`message`, `sound`, `particle`, `damage`, `heal`, `effect`, `summon`, `leap`, `ignite`, `teleport`, `animation`, `command`). `/mobs spawn <mob>` makes one, `/mobs spawner add <name> <mob>` keeps a place filled while players are near. A mob lives while a player is within `despawn-range` and is not carried over a restart; spawners are. Pumpkin 0.2.2 does not say who hurt a creature, so drops go to the player closest to the mob when it was last hit, straight into the inventory (`customitems:<id>` gives an item of CustomItems), and the creature's own drops still fall.
- **Gameplay plugins.** Npcs, Furniture, Crates, Pets, Jobs, Quests, Market, Graves, Rewards, Skills, Clans, VeinMiner, Regions, ChatGuard, Cosmetics and Crops write a commented config or an example to `plugins/data/<id>/` on first start; money goes through Basics. Limits of Pumpkin 0.2.2: an NPC dialog is a chat message with buttons, because a dialog screen sent by a plugin never reaches the client; a kill with a bow does not count for Jobs, Quests or Skills, because the event names the arrow, not the shooter; the extra blocks VeinMiner breaks fire no event, so Jobs, Skills and BlockLog do not see them, and Fortune is not counted; a plugin cannot drop an item, so what VeinMiner, Crops and the rewards give goes straight into the inventory.
- **Plugins talk to each other** when they are installed together: Basics chat reaches DiscordLink and BlockLog and is checked by ChatGuard first, Placeholders reads balances from Basics, prefixes from Perms and tags from Clans, WorldTools edits are logged by BlockLog, Jobs, Quests and Skills count the same actions, an NPC can offer a quest, Furniture, Crates, Cosmetics, Crops and Pets use items of CustomItems and models of Models, Furniture, Crops and VeinMiner check both Claims and Regions before changing blocks, and every plugin leaves players alone until Login has let them in.

## Build

```bash
rustup target add wasm32-wasip2
cargo test --workspace --exclude pregen && cargo test -p pregen --no-default-features
cargo build --release --target wasm32-wasip2 -p basics            # target/wasm32-wasip2/release/basics.wasm
RUST_MIN_STACK=33554432 cargo build --release -p pregen           # target/release/libpregen.so
```

The Pumpkin release is pinned in the workspace `Cargo.toml`. For a newer Pumpkin, change the tag on every Pumpkin line there and rebuild.

| Path | What |
|---|---|
| `<id>/` | One crate per plugin (`scripts-plugin/` holds `scripts`) |
| `common/` | Shared code: coloured text, config and state files, HTTP without blocking the tick, messages between plugins |
| `webserver/` | A very small HTTP server that runs from the server tick: the web map of WorldMap and the pack download of CustomItems and Models |
| `packfile/` | A resource pack as a list of files and the zip that holds them, the same bytes for the same content: shared by CustomItems and Models |
| `scripts/example-model.py` | Writes the example model of Models (`models/src/example.bbmodel`), picture included |
| `scripts/particle-table.py` | Writes `common/src/particles.rs` (particle names) from the WIT file of the pinned Pumpkin tag |
| `tools/mcbot/` | A headless Minecraft 26.3 client for tests: joins, runs a script of commands and movements, prints what the server sent |
| `scripts/console-smoke.py` | Types commands into a Pumpkin console that is a real terminal, the way a hosting panel runs it |
| `scripts/publish.sh` | `--catalog-only` runs the release checks for the public plugins. `scripts/stage-build.py` installs the tested files before switching the manifest |
| `scripts/package-release.py` | Packages a tested public build with its permission example and checksums. Run `python3 scripts/test-release.py` to test packaging and publication locally |
| `scripts/og-image.html`, `scripts/og-image.sh` | Source and renderer of the page's share picture (`site/og.jpg`) and PNG icons |
| `site/` | The static site at pk-plugin.mcsv.me uses HTML, CSS and JavaScript. Artwork in `site/img/` belongs to MCSV and is excluded from the MIT license. Playpen Sans Thai and Sarabun use the OFL (`site/fonts/license.txt`) |
| `docs/` | This README in Thai, Simplified Chinese and Japanese, and its pictures |

## Made by MCSV

<table>
  <tr>
    <td width="96" align="center"><a href="https://mcsv.me"><img src="docs/images/mcsv.webp" alt="MCSV" width="64"></a></td>
    <td>
      These plugins are built and maintained by <a href="https://mcsv.me"><b>MCSV</b></a>, a Minecraft server host based in Thailand.<br>
      On MCSV a Pumpkin server is ready in about 30 seconds, billed by the day, and every plugin here installs from the server's Plugins page.
    </td>
  </tr>
</table>

## License

[MIT](LICENSE). The plugin art in `site/img/` and the MCSV logo in `docs/images/` are MCSV's and are not covered by the MIT license.
