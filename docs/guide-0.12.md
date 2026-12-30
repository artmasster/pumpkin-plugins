# Pumpkin Plugins 0.12

[ไทย](guide-0.12.th.md) · [Installation and downloads](../README.md#install)

Each of these 15 plugins works on its own. Install only the files you want. Use the matching permissions from `pumpkin.toml.example` and start Pumpkin once to generate `plugins/data/<id>/config.toml`. Set `language = "en"` for English. The default is Thai.

A plugin grants `<id>:use` to players by default. Its `<id>:admin` permission defaults to operator level 2. Use the primary command with `version` to check the installed build or `reload` as an admin to apply settings. A rejected reload keeps the active settings. Fix the file and retry. If saved data is unreadable at startup, preserve the files, restore a verified backup and start the server again.

## Travel and courses

- **Waypoints** saves private locations. Try `/wp set lake`, walk away, then use `/wp track lake` for a direction and distance indicator. Use `/wp show lake`, `/wp stop`, `/wp list` or `/wp delete lake`. Share with `/wp share lake Alex`. Alex has 60 seconds by default to use `/wp accept [new-name]` or `/wp decline`. The recipient gets a separate copy.
- **PlayerWarps** publishes a destination with `/pw set bakery`. Find one with `/pw list`, toggle a favourite with `/pw favorite bakery` or use `/pw visit bakery`. Stay still during the two-second warmup. Use `/pw cancel` to stop, `/pw mine` to see yours and `/pw delete bakery` to remove one. Defaults are three warps per owner and a ten-second cooldown.
- **Portals** lets an admin mark opposite corners with `/portal pos1` and `/portal pos2`, stand at an exit and use `/portal create docks`. Players walk into the gate. Check it with `/portal info docks`. Admins can use `/portal disable docks`, move the exit with `/portal exit docks`, then `/portal enable docks`.
- **Parkour** starts a course draft where the admin stands with `/parkour create ridge`. Mark each checkpoint with `/parkour checkpoint`, then stand at the end and use `/parkour finish`. Players use `/parkour info ridge`, stand at the start in survival or adventure and run `/parkour start ridge`. Cross checkpoints on foot in order. Use `/parkour stop` or check `/parkour top ridge`.

Warps and gates require a loaded destination, a solid full block and two clear air blocks. Check Claims access and the Regions entry flag if travel is refused. Basics restrictions and the PvPControl combat timer can also prevent travel. Pregen generates terrain, but does not keep a destination loaded.

## Activities and staff tools

- **SleepVote** uses `/sleepvote night` and `/sleepvote clear`. Check progress with `/sleepvote status` or withdraw with `/sleepvote cancel`. Eligible overworld players count, excluding spectators. Defaults are 50% rounded up, at least one player and 120 seconds.
- **Polls** starts with an admin command such as `/poll create 60 Next event? | Race | Build`. The first number is seconds. Use two to six distinct choices. Players check `/poll status` and vote once with `/poll vote 1`. Totals appear after expiry or `/poll close`. Use `/poll results` for the most recent poll. The saved file contains ballot records.
- **Reports** accepts `/report Alex broken bridge` and `/report mine`. Staff use `/reports list`, `/reports take 1`, `/reports show 1`, `/reports close 1 repaired` and `/reports history`. Staff notes stay out of player responses. Keep personal information out of reports. The server console may record commands.
- **ChatGames** supports `/chatgame start math` and `/chatgame start word` for admins. Players use `/chatgame answer 12` or type the requested word after `answer`. First correct answer scores. Use `/chatgame top` for rankings. Automatic rounds start when `interval-seconds` is set between 30 and 86400 and enough players are online. Zero disables automatic rounds.
- **Leaderboards** reads game statistics. Use `/lb me`, `/lb player Alex` or `/lb top time 1`. Boards are `time`, `mobs`, `kills`, `deaths`, `jumps` and `walk`. Compatible Placeholders integrations can show `%leaderboards_time%` and `%leaderboards_top_time_1_name%`.
- **Menus** opens with `/menu`, `/menu list` or `/menu main`. Edit the generated examples in `config.toml`. Give each button a unique slot in its menu and choose an HTTPS link or a command whose name is listed in `allowed-commands`. Commands run with the clicking player's permissions. Sensitive actions that require consent are blocked.

## Combat and items

**PvPControl** starts with direct player attacks disabled. Both players use `/pvp on` to opt in. Check `/pvp status` and use `/pvp off` to opt out. Defaults are a five-second switch delay and a twenty-second combat lock. Other protection plugins can still cancel damage. Projectiles and indirect damage such as traps are outside this check.

**Trade** and **Vaults** work outside combat in survival or adventure. Both handle the whole unmodified stack in the selected hotbar slot. Items with special data, custom names or enchantments are rejected.

- Stand within six blocks of a partner and hold an offer. Use `/trade Alex`. Alex holds a different offer and runs `/trade accept`. Both check `/trade status` and send `/trade confirm <id>` with the displayed number. A changed offer cancels the swap. Use `/trade cancel` to withdraw. The swap reuses both hand slots even when bags are full. A crash between player saves can still require staff reconciliation. Review both inventories before compensating anyone.
- Use `/pv deposit` or `/pv deposit 4`, `/pv list` and `/pv withdraw 4`. The default vault has 27 slots. Leave a free inventory slot to withdraw. **Back up world player data** alongside plugin data. Vaults stores its contents and unfinished transfer in the player's persistent data under `vaults:contents_v1`. If recovery cannot establish what moved, the vault locks. Keep the player's data and inventory together during recovery.

## Rewards and server voting

**Redeem** awards points independently. Coin rewards in Redeem and Voting need Basics 0.12 or later. Set `coins = 0` to run without money. BlockLog and Scripts omit sensitive commands, but the server itself may log them. Never use passwords or tokens as reward codes.

Edit the existing example in `plugins/data/redeem/config.toml`. Replace the sample code with a new code before setting `enabled = true`. Use a stable campaign ID to retain its usage counts. An expiry of zero means no expiry. Otherwise supply a Unix timestamp in **seconds**.

```toml
[[campaigns]]
id = "opening"
code = "CHANGE-ME"
enabled = false
limit = 100
per-player = 1
until = 0
points = 10
coins = 0
```

Use `/redeem reload`, then `/redeem <code>` and `/redeem status`. The points placeholder is `%redeem_points%`. Retry an outstanding payment with `/redeem claim`. A code that requires money is not consumed if Basics cannot confirm receipt support.

**Voting** shows links with `/vote list`, standings with `/vote top` and your balance with `/vote status`. Use `/vote claim` for money or `%voting_votes%` to display votes. The plugin grants no points for simply clicking a link.

Start in console-only mode in `plugins/data/voting/config.toml`. Keep `port` above all site tables. Replace the disabled example with your details.

```toml
port = 0

[[sites]]
id = "main"
service = "Example"
url = "https://example.org/vote"
enabled = false
token = ""
coins = 0
cooldown-seconds = 3600
```

After enabling a site and running `/vote reload`, a trusted console or RCON integration may send `vote credit Alex main event-001` for a verified vote. Use the same event ID when retrying. Console IDs are retained for 90 days. The site cooldown also applies.

To receive [NuVotifier v2](https://github.com/NuVotifier/NuVotifier/wiki/Technical-QA) directly, use a separately allocated TCP port of 1024 or higher. Configure the provider's service name, a private matching token of 16–256 printable ASCII characters without spaces, and the same port at both ends. Use a unique token for each provider. Keep the server clock synchronized. The receiver checks signed votes within five minutes and supports v2 only. Votes without a UUID use the Minecraft name for credit, so protect player identity before enabling monetary rewards. The port is disabled by default. Keep it at zero if the host does not allocate a port or the provider cannot send v2 votes.
