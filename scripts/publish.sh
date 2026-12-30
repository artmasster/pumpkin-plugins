#!/usr/bin/env bash
# Build MCSV's own Pumpkin plugins for the Pumpkin tag pinned in Cargo.toml, check that the matching
# Pumpkin release loads them, then publish them to /opt/mcsv/pumpkin-plugins where the API installs
# them from (services::pumpkin_plugins reads manifest.json).
#
# Native plugins (.so) must be built for the exact Pumpkin tag (plugin-API version check), so every
# Pumpkin tag MCSV sells needs one run of this script. WASM plugins keep loading on newer Pumpkin, but
# they are rebuilt and tested with the same tag so one manifest entry covers both.
# This is the release gate MCSV runs for its own hosting; README.md covers a plain build.
#
# Usage: scripts/publish.sh [--catalog-only]  (builds are CPU-capped)
# --catalog-only builds the public set, preserving any existing Voice entry.
# New Pumpkin tag: change the tag on every Pumpkin line of Cargo.toml first, fix the build, then run.
# New plugin: add one line to WASM_PLUGINS below (and the catalog entry in the API).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEST_ROOT="${PUMPKIN_PLUGINS_DIST:-/opt/mcsv/pumpkin-plugins}"
# Perms: the web editor this build uses when config.toml names none. A plain `cargo build` has
# none (the editor is off); MCSV's builds point at its own service.
export PERMS_EDITOR_URL="${PERMS_EDITOR_URL-https://perms.mcsv.me}"
# The image Pumpkin servers run on (version_fetcher::fetch_pumpkin), without a JVM
IMAGE="ghcr.io/parkervcp/yolks:debian"

# WASM plugins: id | name its `version` command prints | sandbox permissions | console commands (`;` between).
# The console commands are typed into a TTY console during the test: every plugin must answer its own
# commands, with arguments, without taking the server down. The first one must print "<Name> <version>".
WASM_PLUGINS=(
  "basics|Basics|fs.read.data fs.write.data|basics version;basics reload;rank list;setrank Nobody vip;warp;tempban Nobody 1h test;warn Nobody test;lag;sun;shop;trash;repair all Nobody;sudo Nobody spawn;holo list"
  "tablist|TabList|fs.read.data fs.write.data|tablist version;tablist reload"
  "worldtools|WorldTools|fs.read.data fs.write.data|worldtools version;worldtools help;worldtools reload;worldtools schem list;worldtools set oak_stairs[facing=north]"
  "login|Login|fs.read.data fs.write.data|auth version;auth status;auth reload;auth info Nobody;authme status;login x"
  "monitor|Monitor|fs.read.data fs.write.data|spark version;spark reload;tps;spark health;spark ping Nobody;spark entities;monitor tps"
  "cleaner|Cleaner|fs.read.data fs.write.data|cleaner version;cleaner reload;cleaner check;lagg clear"
  "discordlink|DiscordLink|fs.read.data fs.write.data http.outbound network.dns|discordlink version;discordlink reload;discordlink status;discord"
  "claims|Claims|fs.read.data fs.write.data|claims version;claims reload;claimslist;adjustclaimblocks Nobody 5"
  "motd|Motd|fs.read.data fs.write.data|maintenance version;maintenance status;maintenance add Nobody;maintenance remove Nobody;maintenance reload"
  "scripts|Scripts|fs.read.data fs.write.data|sk version;sk list;sk info;sk reload all;sk enable welcome;sk reload welcome;sk disable welcome;scripts list"
  "perms|Perms|fs.read.data fs.write.data http.outbound network.dns|lp info;lp sync;lp listgroups;lp creategroup smoketest 5;lp group smoketest permission set basics:command.fly true;lp user Nobody info;lp group smoketest meta settempprefix 5 X 1m;lp log recent;lp deletegroup smoketest;perms listgroups;lp editor;lp applyedits Ab3dEf7hJk;lp applyedits x"
  "worldmap|WorldMap|fs.read.data fs.write.data network.tcp.bind|worldmap version;worldmap status;worldmap render 2;worldmap export overworld;worldmap pause;worldmap resume;worldmap web;worldmap web 25599;worldmap web off"
  "placeholders|Placeholders|fs.read.data fs.write.data|papi version;papi list;papi parse --null %server_online%/%server_max_players% %custom_discord% 100%;papi parse Nobody x;papi reload"
  "skins|Skins|fs.read.data fs.write.data http.outbound network.dns|skin version;skin info Nobody;skin set bad!name Nobody;skin clear Nobody;skin reload;skin"
  "resourcepack|ResourcePack|fs.read.data fs.write.data http.outbound network.dns|rp version;rp list;rp status Nobody;rp send Nobody;rp hash;rp reload"
  "imagemap|ImageMap|fs.read.data fs.write.data http.outbound network.dns|imagemap version;imagemap reload;imagemap list all;imagemap new http://127.0.0.1/x.png;imagemap file nope.png;imagemap delete nope;tomap"
  "blocklog|BlockLog|fs.read.data fs.write.data|co version;co reload;co status;co lookup u:Nobody t:1h r:#global;coreprotect near;co purge t:1h;co purge t:30d u:Nobody;co rollback t:30d u:Nobody #count;blocklog status"
  "customitems|CustomItems|fs.read.data fs.write.data network.tcp.bind|customitems version;customitems list 1;customitems give Nobody ruby 2;customitems pack;customitems pack send Nobody;customitems glyphs;customitems reload;citems info;craft"
  "models|Models|fs.read.data fs.write.data network.tcp.bind|models version;models list;models info example;models info;models pack;models pack send Nobody;models near;models play 1 idle loop;models stat;models sweep;models reload;model list"
  "mobs|Mobs|fs.read.data fs.write.data|mobs version;mobs list;mobs info;mobs info nobody;mobs spawn nobody;mobs near;mobs killall;mobs spawner list;mobs spawner remove nope;mobs stat;mobs reload;mob list"
  "cosmetics|Cosmetics|fs.read.data fs.write.data|cosmetics version;cosmetics list;cosmetics info;cosmetics wear nope Nobody;cosmetics remove all Nobody;cosmetics reload;wardrobe"
  "crops|Crops|fs.read.data fs.write.data|crops version;crops list;crops info;crops near;crops grow 5;crops reload;crop"
  "npcs|Npcs|fs.read.data fs.write.data|npc version;npc list;npc info;npc create smoke;npc select nope;npc reload;npctalk nope 0"
  "furniture|Furniture|fs.read.data fs.write.data|furniture version;furniture list;furniture info stool;furniture give Nobody stool;furniture reload"
  "crates|Crates|fs.read.data fs.write.data|crates version;crates list;crates info basic;crates key Nobody basic 1;crates preview basic;crates set basic;crates reload"
  "pets|Pets|fs.read.data fs.write.data|pets version;pets list;pets call dog;pets name x;pets reload;pet"
  "jobs|Jobs|fs.read.data fs.write.data|jobs version;jobs info miner;jobs top;jobs stats Nobody;jobs setlevel Nobody miner 5;jobs join miner;jobs reload"
  "quests|Quests|fs.read.data fs.write.data|quests version;quests list;quests reset Nobody;quests complete Nobody first;quests abandon x;quests reload"
  "market|Market|fs.read.data fs.write.data|market version;market info;market sell 100;market mine;market remove 1;market reload;ah"
  "graves|Graves|fs.read.data fs.write.data|graves version;graves list;graves list all;graves tp 1;graves remove 1;graves reload"
  "rewards|Rewards|fs.read.data fs.write.data|daily version;daily claim;daily playtime;daily reset Nobody;daily reload;rewards"
  "skills|Skills|fs.read.data fs.write.data|skills version;skills top;skills stats Nobody;skills setlevel Nobody mining 5;skills reload"
  "clans|Clans|fs.read.data fs.write.data|clan version;clan list;clan info NOPE;clan create TEST Test;clan delete NOPE;clan reload;cc hello"
  "veinminer|VeinMiner|fs.read.data fs.write.data|veinminer version;veinminer reload;veinminer;vm;vm status"
  "regions|Regions|fs.read.data fs.write.data|rg version;rg list;rg info __global__;rg flag __global__ pvp deny;rg flag __global__ pvp;rg flag __global__ pvp none;rg flag __global__ pvp;rg priority x 1;rg remove x;rg reload"
  "chatguard|ChatGuard|fs.read.data fs.write.data|chatguard version;chatguard test hello there;chatguard test fuck you;chatguard reload"
  "waypoints|Waypoints|fs.read.data fs.write.data|wp version;wp list;waypoints reload"
  "playerwarps|PlayerWarps|fs.read.data fs.write.data|pwarp version;pw list;pw reload"
  "portals|Portals|fs.read.data fs.write.data|portal version;portal list;portal reload"
  "parkour|Parkour|fs.read.data fs.write.data|parkour version;parkour list;parkour reload"
  "sleepvote|SleepVote|fs.read.data fs.write.data|sleepvote version;sleepvote status;sleepvote reload"
  "polls|Polls|fs.read.data fs.write.data|poll version;poll status;poll results;poll reload"
  "reports|Reports|fs.read.data fs.write.data|report version;report list;report reload"
  "chatgames|ChatGames|fs.read.data fs.write.data|chatgame version;chatgame top;chatgame status;chatgame reload"
  "leaderboards|Leaderboards|fs.read.data fs.write.data|leaderboard version;lb list;lb top;lb reload"
  "menus|Menus|fs.read.data fs.write.data|menu version;menu list;menu reload"
  "pvpcontrol|PvPControl|fs.read.data fs.write.data|pvp version;pvp status;pvp reload"
  "trade|Trade|fs.read.data fs.write.data|trade version;trade help;trade reload"
  "vaults|Vaults|fs.read.data fs.write.data|vault version;vault help;vault reload"
  "redeem|Redeem|fs.read.data fs.write.data|redeem version;redeem status;redeem reload"
  "voting|Voting|fs.read.data fs.write.data network.tcp.bind|vote version;vote list;vote top;vote reload"
  "voice|Voice|fs.read.data fs.write.data network.udp network.dns|voice status;voice 123456;voicemute Nobody;voiceunmute Nobody;voice"
)

cd "$ROOT"
MODE=all
case "$*" in
  "") ;;
  --catalog-only)
    MODE=catalog
    selected=()
    for line in "${WASM_PLUGINS[@]}"; do
      [[ "$line" == voice\|* ]] || selected+=("$line")
    done
    WASM_PLUGINS=("${selected[@]}")
    ;;
  *) echo "usage: scripts/publish.sh [--catalog-only]" >&2; exit 2 ;;
esac
TAG="$(sed -nE 's/^pumpkin-plugin-api = .*tag = "([^"]+)".*/\1/p' Cargo.toml)"
[[ "$TAG" =~ ^[0-9]+\.[0-9]+\.[0-9]+\+[0-9.]+-[0-9.]+$ ]] || { echo "unexpected Pumpkin tag: '$TAG'" >&2; exit 2; }
PINS="$(grep -c 'github.com/Pumpkin-MC/Pumpkin' Cargo.toml)"
[ "$(grep -c "tag = \"$TAG\"" Cargo.toml)" = "$PINS" ] || { echo "Cargo.toml pins more than one Pumpkin tag" >&2; exit 2; }
VERSION="$(sed -n '/^\[workspace.package\]/,/^\[/ s/^version = "\(.*\)"/\1/p' Cargo.toml)"
echo "MCSV Pumpkin plugins $VERSION for Pumpkin $TAG (${#WASM_PLUGINS[@]} WASM + pregen)"

IDS=()
PACKAGES=()
for line in "${WASM_PLUGINS[@]}"; do
  id="${line%%|*}"
  IDS+=("$id")
  PACKAGES+=(-p "$id")
done

cap() { systemd-run --scope -q -p CPUQuota=400% nice -n 19 env CARGO_BUILD_JOBS=4 "$@"; }
cap cargo test --locked -q -p pregen --no-default-features
cap cargo test --locked -q -p mcsv-common -p mcsv-web -p mcsv-pack "${PACKAGES[@]}"
cap cargo build --locked --release -q --target wasm32-wasip2 "${PACKAGES[@]}"
RUST_MIN_STACK=33554432 cap cargo build --locked --release -q -p pregen
SO="$ROOT/target/release/libpregen.so"
test -s "$SO"
for id in "${IDS[@]}"; do
  test -s "$ROOT/target/wasm32-wasip2/release/$id.wasm" || { echo "$id.wasm was not built" >&2; exit 1; }
done
# The panel shows a plugin as running only while it keeps plugins/data/<id>/status.json
# (c::mark_running in on_load); Models, Mobs and the 0.10.0 set first shipped without it
for id in "${IDS[@]}"; do
  src="$ROOT/$id/src"; [ -d "$src" ] || src="$ROOT/$id-plugin/src"
  grep -rqE 'mark_running|"status\.json"|register_plugin!\(kit::App<' "$src" || { echo "$id never writes status.json (c::mark_running): the panel would show it as waiting for a restart" >&2; exit 1; }
done

# The Pumpkin release this tag ships, checked against its own checksums
LAB_ROOT="${PUMPKIN_SMOKE_ROOT:-/var/tmp/mcsv-pumpkin-plugins-smoke}"
mkdir -p "$LAB_ROOT"
WORK="$(mktemp -d "$LAB_ROOT/$TAG.XXXXXXXX")"
echo "Test directory: $WORK"
mkdir -p "$WORK/plugins"
ENC_TAG="${TAG//+/%2B}"
curl -fsSL --retry 2 --max-time 180 -o "$WORK/pumpkin" "https://github.com/Pumpkin-MC/Pumpkin/releases/download/${ENC_TAG}/pumpkin-X64-Linux"
curl -fsSL --retry 2 --max-time 60 "https://github.com/Pumpkin-MC/Pumpkin/releases/download/${ENC_TAG}/checksums.sha256" \
  | awk -v f="$WORK/pumpkin" '$2 ~ /pumpkin-X64-Linux$/ {print $1"  "f}' | sha256sum -c -
chmod 755 "$WORK/pumpkin"

# The plugin must not need a newer glibc than Pumpkin itself (the server image only has to run Pumpkin)
glibc_max() { objdump -T "$1" | grep -o 'GLIBC_[0-9.]*' | sed 's/GLIBC_//' | sort -uV | tail -1; }
NEED="$(glibc_max "$SO")"
HAVE="$(glibc_max "$WORK/pumpkin")"
[ "$(printf '%s\n%s\n' "$NEED" "$HAVE" | sort -V | tail -1)" = "$HAVE" ] \
  || { echo "libpregen.so needs glibc $NEED, Pumpkin only $HAVE" >&2; exit 1; }

# Smoke test on the server image: every plugin loads and gets exactly the permissions the panel
# will approve for it, without a prompt in the console
cp "$SO" "$WORK/plugins/"
printf '[networking.bedrock]\nenabled = false\n' > "$WORK/pumpkin.toml"
CONSOLE=()
for line in "${WASM_PLUGINS[@]}"; do
  IFS='|' read -r id _name perms commands <<< "$line"
  cp "$ROOT/target/wasm32-wasip2/release/$id.wasm" "$WORK/plugins/"
  quoted="$(printf '"%s", ' $perms)"
  printf '[plugins.overrides.%s]\nallowed_permissions = [%s]\n' "$id" "${quoted%, }" >> "$WORK/pumpkin.toml"
  IFS=';' read -ra list <<< "$commands"
  CONSOLE+=("${list[@]}")
done
CONSOLE+=("pregen version" "chunky version" "pregen reload" "pregen progress")
docker run --rm --network none --user "$(id -u):$(id -g)" --cpus 2 --memory 2g -v "$WORK:/home/container" \
  -e STARTUP='timeout -k 20 -s INT 70 ./pumpkin' "$IMAGE" > "$WORK/smoke.log" 2>&1 || true
sed -i 's/\x1b\[[0-9;]*m//g' "$WORK/smoke.log"
for p in pregen "${IDS[@]}"; do
  if ! grep -Fq "Loaded $p ($VERSION)" "$WORK/smoke.log"; then
    grep -i -E 'error|mismatch|panic|permission' "$WORK/smoke.log" | head -20 >&2
    echo "smoke test: $p did not load, nothing published (log: $WORK/smoke.log)" >&2
    exit 1
  fi
done
if ! grep -q 'Server is now running' "$WORK/smoke.log" || ! grep -q 'The server has stopped' "$WORK/smoke.log" ||
   grep -Eiq 'panicked|wasm trap|failed to (load|initialize) plugin|error while executing at wasm' "$WORK/smoke.log"; then
  echo "Unclean smoke test (log: $WORK/smoke.log)" >&2
  exit 1
fi
echo "smoke test passed (${#IDS[@]} WASM + pregen loaded)"

# Console test with a TTY, like on a node: rustyline asks the command tree for suggestions on every
# key, a path the piped run above never takes. Commands with arguments from every plugin must answer
# and the server must still be up for our `stop` (Basics 0.2.0, then named Nexus, crashed Pumpkin 0.2.2 here).
if ! SMOKE_VERSION="$VERSION" SMOKE_LIMIT=$(( ${#CONSOLE[@]} * 3 + 90 )) python3 -I "$ROOT/scripts/console-smoke.py" "$WORK" "${CONSOLE[@]}" > "$WORK/console.log" 2>&1; then
  tail -30 "$WORK/console.log" >&2
  echo "console test failed, nothing published (log: $WORK/console.log)" >&2
  exit 1
fi
for line in "${WASM_PLUGINS[@]}" "pregen|Pregen||"; do
  IFS='|' read -r _id name _rest <<< "$line"
  if ! grep -Fq "$name $VERSION" "$WORK/console.log"; then
    echo "console test: no \"$name $VERSION\" answer, nothing published (log: $WORK/console.log)" >&2
    exit 1
  fi
done
echo "console test passed (${#CONSOLE[@]} commands)"

# Publish the exact bytes that went through both tests. A manifest switch is
# atomic even when an API process still has the previous version open.
python3 -I "$ROOT/scripts/stage-build.py" "$DEST_ROOT" "$WORK/plugins" "$TAG" "$VERSION" "$MODE" "${IDS[@]}"
