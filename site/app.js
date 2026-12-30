'use strict';
// Public release data. This page runs offline once its static assets have loaded.

// The release the download buttons point at: files attached to the GitHub release of this tag.
// `sizes` are the attached files' byte counts (written when the release is made).
const RELEASE = {
  version: '0.12.0', tag: 'v0.12.0', date: '2026-12-30', zip: 'pumpkin-plugins-0.12.0.zip',
  sizes: {
    'basics.wasm': 1804408, 'blocklog.wasm': 1385704, 'chatgames.wasm': 978552, 'chatguard.wasm': 1005314,
    'claims.wasm': 1156180, 'clans.wasm': 1055406, 'cleaner.wasm': 1004629, 'cosmetics.wasm': 1160748,
    'crates.wasm': 1125989, 'crops.wasm': 1195289, 'customitems.wasm': 1309155, 'discordlink.wasm': 1104106,
    'furniture.wasm': 1141109, 'graves.wasm': 1061151, 'imagemap.wasm': 1309895, 'jobs.wasm': 1153069,
    'leaderboards.wasm': 1007901, 'libpregen.so': 42369632, 'login.wasm': 1120323,
    'market.wasm': 1113313, 'menus.wasm': 1021983, 'mobs.wasm': 1195263, 'models.wasm': 1530276,
    'monitor.wasm': 1026869, 'motd.wasm': 990779, 'npcs.wasm': 1192520, 'parkour.wasm': 1055324,
    'perms.wasm': 1623644, 'pets.wasm': 1140964, 'placeholders.wasm': 996083, 'playerwarps.wasm': 1097723,
    'polls.wasm': 973773, 'portals.wasm': 1057685, 'pumpkin-plugins-0.12.0.zip': 26815900,
    'pvpcontrol.wasm': 986035, 'quests.wasm': 1174444, 'redeem.wasm': 1067143, 'regions.wasm': 1065895,
    'reports.wasm': 965416, 'resourcepack.wasm': 1105212, 'rewards.wasm': 1053056,
    'scripts.wasm': 1883842, 'skills.wasm': 1136523, 'skins.wasm': 1126544, 'sleepvote.wasm': 929836,
    'tablist.wasm': 1017859, 'trade.wasm': 984346, 'vaults.wasm': 979983, 'veinminer.wasm': 1015005,
    'voting.wasm': 1188237, 'waypoints.wasm': 1024171, 'worldmap.wasm': 1329313, 'worldtools.wasm': 1213160,
  },
};
const VERSION = RELEASE.version;
const GH = 'https://github.com/artmasster/pumpkin-plugins';
const download = (file) => `${GH}/releases/download/${RELEASE.tag}/${file}`;
const fileOf = (p) => (p.native ? 'libpregen.so' : `${p.id}.wasm`);

// Newest first. Only link entries that have a public GitHub release.
const HISTORY = [
  { v: '0.12.0', d: '2026-12-30', th: 'เพิ่ม 15 ปลั๊กอิน รวม 52 ตัว เปิดจุดวาร์ป สร้างสนามกระโดด แลกของ ฝากของ จัดโหวต และรับแจ้งปัญหาในเกมได้แล้ว', en: '15 new plugins bring the collection to 52. Publish warps, build parkour courses, trade and store items, run polls and handle player reports.' },
  { v: '0.11.0', tag: 'v0.11.0', d: '2026-12-29', th: 'ทั้ง 37 ตัวเก็บค่าที่ใช้งานอยู่เมื่อโหลดไฟล์ใหม่ไม่ผ่าน ปรับการจ่ายเงินในตลาด การส่งไอเท็ม และการป้องกันพื้นที่ พร้อมให้ Pregen ทำงานใหญ่ต่อได้เร็วขึ้น', en: 'All 37 plugins now keep the last working settings on a failed reload. Market payments, item delivery and land protection have been updated. Pregen resumes large jobs faster.' },
  { v: '0.10.2', d: '2026-12-28', th: 'MCSV ปรับการปัดเศษราคาขาย ค่าธรรมเนียมและยอดที่ผู้ขายได้รับใน Market ให้ตรงกันถึงหลักสตางค์', en: 'On MCSV, Market prices, fees and seller payouts now use consistent rounding to the nearest cent.' },
  { v: '0.10.1', tag: 'v0.10.1', d: '2026-11-20', th: 'เปิดให้ดาวน์โหลดเพิ่ม 16 ตัว รวมเป็น 37 ตัว มีทั้ง NPC อาชีพ เควสต์ แคลน ตลาด กล่องสุ่ม สัตว์เลี้ยงและระบบปลูกผัก', en: 'The collection grows to 37 plugins. The 16 new downloads include NPCs, jobs, quests, clans, a marketplace, crates, pets and crops.' },
  { v: '0.10.0', d: '2026-11-19', th: 'เปิดให้ใช้ปลั๊กอินใหม่ 16 ตัวบนเซิร์ฟ MCSV ก่อนเปิดให้ดาวน์โหลดในรุ่น 0.10.1', en: 'MCSV servers received the 16 new plugins ahead of the public download in version 0.10.1.' },
  { v: '0.9.0', tag: 'v0.9.0', d: '2026-11-16', th: 'เพิ่ม Models (โมเดลเคลื่อนไหวจากไฟล์ Blockbench) และ Mobs (mob กำหนดเอง มี skill ของดรอป และจุดเกิด) รวมเป็น 21 ตัว', en: 'Models loads animated Blockbench files. Mobs adds custom creatures with skills, drops and spawners.' },
  { v: '0.8.0', tag: 'v0.8.0', d: '2026-11-16', th: 'เพิ่ม CustomItems สำหรับสร้างไอเท็มหน้าตาเฉพาะเซิร์ฟ พร้อมระบบส่ง resource pack และหน้าต่างคราฟ รวมเป็น 19 ตัว', en: 'CustomItems adds custom item textures, builds and sends a resource pack and provides a crafting menu.' },
  { v: '0.7.1', tag: 'v0.7.1', d: '2026-11-14', th: 'รุ่นแรกที่เปิดให้ดาวน์โหลดบน GitHub · หน้าเว็บแก้สิทธิ์ของ Perms ปิดไว้จนกว่าจะตั้ง editor-url เอง', en: 'First release with downloads on GitHub. The Perms web editor stays off until you set editor-url.' },
  { v: '0.7.0', d: '2026-11-14', th: 'เพิ่ม ResourcePack, Skins, Placeholders และ ImageMap รวมเป็น 18 ตัว', en: 'ResourcePack, Skins, Placeholders and ImageMap bring the total to 18 plugins.' },
  { v: '0.6.2', d: '2026-11-14', th: 'Perms มีหน้าเว็บแก้สิทธิ์ /lp editor แบบ LuckPerms', en: 'Perms gets a LuckPerms-style web editor, /lp editor.' },
  { v: '0.6.1', d: '2026-11-14', th: 'WorldMap เปิดเว็บแผนที่สดได้เองจากพอร์ตของเซิร์ฟ', en: 'WorldMap serves a live web map from a server port.' },
  { v: '0.6.0', d: '2026-11-13', th: 'เปลี่ยนชื่อทุกตัวเป็นชื่อที่อ่านแล้วรู้ว่าทำอะไร (เช่น Nexus เป็น Basics) ข้อมูลเดิมย้ายตามให้เอง', en: 'Plugins get descriptive names. Nexus becomes Basics, and existing data moves automatically.' },
  { v: '0.5.2', d: '2026-11-13', th: 'WorldTools และ Perms รอบสอง · Claims กันธนูยิงในที่ดิน', en: 'Updates WorldTools and Perms. Claims blocks arrows on claimed land.' },
  { v: '0.5.1', d: '2026-11-12', th: 'เพิ่ม WorldMap · Basics มีร้านค้า เมนูหีบ และป้ายลอย', en: 'Adds WorldMap and brings a shop, chest menus and holograms to Basics.' },
  { v: '0.5.0', d: '2026-11-12', th: 'เพิ่ม Perms, Login, Claims, BlockLog, Scripts, DiscordLink, Monitor, Cleaner และ Motd ปลั๊กอินส่งข้อมูลถึงกันได้แล้ว', en: 'Adds Perms, Login, Claims, BlockLog, Scripts, DiscordLink, Monitor, Cleaner and Motd. Plugins can now share data.' },
  { v: '0.4.1', d: '2026-11-11', th: 'WorldTools งานใหญ่ไม่ทำให้เซิร์ฟกระตุก', en: 'Big WorldTools jobs no longer stall the server.' },
  { v: '0.4.0', d: '2026-11-11', th: 'เพิ่ม TabList และ WorldTools · Basics มีคำสั่งชุดที่สาม', en: 'Adds TabList, WorldTools and more Basics commands.' },
  { v: '0.3.0', d: '2026-11-11', th: 'Basics เพิ่ม jail, freeze, warn, tempban, vanish และการขายของ ส่วน Pregen พักเองเมื่อเซิร์ฟช้า', en: 'Basics adds jail, freeze, warn, tempban, vanish and selling. Pregen pauses when the server is slow.' },
  { v: '0.2.2', d: '2026-11-11', th: 'แก้เซิร์ฟดับเมื่อพิมพ์คำสั่งที่มี argument ใน console · Pregen ทำงานต่อหลังรีสตาร์ต', en: 'Fixes a crash when typing command arguments in the console. Pregen resumes after a restart.' },
  { v: '0.2.0', d: '2026-11-10', th: 'Basics เพิ่มยศ แชต mute kit จดหมาย AFK และสุ่มเทเลพอร์ต', en: 'Basics adds ranks, chat, mute, kits, mail, AFK and random teleport.' },
  { v: '0.1.0', d: '2026-11-10', th: 'เปิดตัว Pregen และ Basics', en: 'The first version includes Pregen and Basics.' },
];
const SHOWN_RELEASES = 4;
const PREVIEW_COUNT = 9;

const BASE = ['fs.read.data', 'fs.write.data'];
const NET = ['http.outbound', 'network.dns'];

// id, name, what it stands in for (and other names people type), category, text, commands, extra sandbox permissions, related plugin ids
const PLUGINS = [
  { id: 'basics', name: 'Basics', rep: 'CMI / EssentialsX', aka: 'essentials essx cmi homes warp tpa economy kit nexus money เงิน วาร์ป ตั้งบ้าน /sethome /back /fly /sell /shop /mail /mute /vanish /heal /setrank /perm /tempban /warn /jail /freeze /sc /worth /trash /invsee /repair /holo /gm /lag /m', cat: 'core', rel: ['perms', 'placeholders', 'discordlink'],
    th: 'ตั้งบ้าน จุดวาร์ป เทเลพอร์ต จัดการยศ แชต ชุดของเริ่มต้นและระบบเงิน',
    en: 'Set homes and warps, teleport, manage ranks and chat, give kits and run the economy.',
    tip: { en: 'Use /basics for the full command list. Its economy also handles transactions for Market and job payouts.',
      th: 'พิมพ์ /basics เพื่อดูคำสั่งทั้งหมด ระบบเงินของ Basics ใช้กับการซื้อขายใน Market และการจ่ายค่าอาชีพใน Jobs ด้วย' },
    cmds: ['/home', '/warp', '/spawn', '/tpa <player>', '/rtp', '/kit', '/rank', '/balance', '/pay <player> <amount>', '/basics', '/basics reload'] },
  { id: 'perms', name: 'Perms', rep: 'LuckPerms', aka: 'lp permissions permissionsex groupmanager rank สิทธิ ยศ กลุ่ม charter luckyperms /perms', cat: 'core', extra: NET, rel: ['basics', 'tablist', 'placeholders'],
    th: 'จัดกลุ่ม สืบทอดสิทธิ์ ตั้งคำนำหน้าชื่อ และให้สิทธิ์ชั่วคราวด้วยคำสั่ง /lp',
    en: 'Manage groups, inheritance, prefixes and temporary permissions with familiar /lp commands.',
    tip: { en: 'The public download needs your own editor service for /lp editor. All permission settings are also available through /lp.',
      th: 'ถ้าโหลดไฟล์ไปลงเอง ต้องตั้งบริการ editor ก่อนใช้ /lp editor ส่วนคำสั่ง /lp ใช้จัดการสิทธิ์ได้ครบโดยไม่ต้องมีเว็บ' },
    cmds: ['/lp user <name> permission set <node>', '/lp group <group> parent add <parent>', '/lp creategroup <name>', '/lp listgroups', '/lp sync', '/lp editor'] },
  { id: 'login', name: 'Login', rep: 'AuthMe', aka: 'authme register password nlogin offline cracked รหัสผ่าน เข้าระบบ สมัคร ล็อกอิน ล็อกอินออฟไลน์ passport /unregister /authme', cat: 'core', rel: ['basics', 'skins'],
    th: 'ให้ผู้เล่นสมัครและเข้าสู่ระบบด้วยรหัสผ่าน ป้องกันการสวมชื่อบนเซิร์ฟ offline mode',
    en: 'Protect names on offline-mode servers with registration and password login.',
    tip: { en: 'Switching from AuthMe? Login can import AuthMe password hashes.',
      th: 'ถ้าย้ายมาจาก AuthMe สามารถนำเข้าแฮชรหัสผ่านเดิมได้' },
    cmds: ['/register <password> <password>', '/login <password>', '/changepassword <current> <new>', '/logout', '/auth status', '/auth reload'] },
  { id: 'placeholders', name: 'Placeholders', rep: 'PlaceholderAPI', aka: 'papi placeholder variables', cat: 'core', rel: ['basics', 'perms', 'tablist', 'clans'],
    th: 'ใช้ตัวแปรอย่าง %player_name% ยอดเงินและคำนำหน้าชื่อในปลั๊กอินอื่น',
    en: 'Use variables like %player_name%, balances and group prefixes in other plugins.',
    tip: { en: 'Install the plugin that provides the value. Basics supplies balances, Perms supplies prefixes and Clans supplies clan tags.',
      th: 'ติดตั้งตัวที่ให้ข้อมูลด้วย เช่น Basics สำหรับยอดเงิน Perms สำหรับคำนำหน้าชื่อ และ Clans สำหรับแท็กแคลน' },
    cmds: ['/papi parse <player> %player_name%', '/papi list', '/papi reload'] },
  { id: 'claims', name: 'Claims', rep: 'GriefPrevention', aka: 'grief protection land claim towny residence ที่ดิน กันเกรียน homestead /accesstrust /adjustclaimblocks /claimexplosions /containertrust /deleteclaim /ignoreclaims /transferclaim', cat: 'guard', rel: ['regions', 'furniture', 'crops', 'veinminer', 'blocklog'],
    th: 'จองที่ดินด้วยพลั่วทอง แล้วเลือกว่าจะให้ใครสร้างของหรือเปิดหีบในพื้นที่ได้',
    en: 'Use a golden shovel to claim land and choose who can build or open chests there.',
    tip: { en: 'Use /trustlist to review access. You can grant access to containers separately from building rights.',
      th: 'ดูสิทธิ์ด้วย /trustlist สิทธิ์เปิดกล่องแยกจากสิทธิ์สร้างในพื้นที่ได้' },
    cmds: ['/claim', '/trust <player>', '/untrust <player>', '/trustlist', '/claimslist', '/abandonclaim', '/claims reload'] },
  { id: 'blocklog', name: 'BlockLog', rep: 'CoreProtect', aka: 'co coreprotect rollback logblock prism grief log ย้อนโลก เช็กบล็อก ย้อนคืน chronicle /coreprotect', cat: 'guard', rel: ['worldtools', 'basics'],
    th: 'ตรวจว่าใครแก้บล็อก เปิดหีบ พิมพ์แชตหรือใช้คำสั่ง แล้วเลือกย้อนหรือคืนการเปลี่ยนแปลง',
    en: 'Inspect block changes, containers, messages and commands. Roll changes back or restore them.',
    tip: { en: 'Use /co inspect to check a change first. Restrict a rollback by player, time and radius.',
      th: 'ใช้ /co inspect ตรวจดูก่อนย้อนการแก้ไข แล้วจำกัดขอบเขตด้วยชื่อผู้เล่น ช่วงเวลาและรัศมี' },
    cmds: ['/co inspect', '/co lookup u:<name> t:1h r:20', '/co rollback u:<name> t:1h r:20', '/co restore u:<name> t:1h r:20', '/co undo'] },
  { id: 'regions', name: 'Regions', rep: 'WorldGuard', aka: 'worldguard wg region regions flags protect spawn pvp เขตแดน ป้องกันพื้นที่ /region /regions', cat: 'guard', rel: ['claims', 'furniture', 'crops', 'veinminer'],
    th: 'กำหนดเขตและตั้งกฎเรื่องการสร้าง การต่อสู้ การเกิดของม็อบ ระเบิดและไฟลาม',
    en: 'Define protected regions and set rules for building, PvP, mob spawns, explosions and fire.',
    tip: { en: 'Use __global__ for world-wide rules. Leave out the flag value to check it, or use none to clear it.',
      th: 'ใช้ __global__ ตั้งกฎทั้งโลก อ่านค่าเดิมโดยไม่ต้องระบุค่าใหม่ หรือล้างค่าด้วย none' },
    cmds: ['/rg pos1', '/rg pos2', '/rg define <name>', '/rg flag <region> <flag>', '/rg flag <region> <flag> <value>', '/rg flag <region> <flag> none', '/rg addmember <region> <player>', '/rg list'] },
  { id: 'chatguard', name: 'ChatGuard', rep: 'ChatControl', aka: 'chatcontrol chat filter swear censor spam antispam advertising กันสแปม แชท หยาบ', cat: 'guard', rel: ['basics'],
    th: 'กรองคำหยาบไทยและอังกฤษแม้เขียนเลี่ยง กันโฆษณา IP และโดเมน ข้อความซ้ำและสแปม',
    en: 'Filter disguised Thai and English profanity, IP and domain ads, repeated messages and spam.',
    tip: { en: 'Edit words.txt and use /chatguard test to check how a message will be filtered.',
      th: 'แก้คำที่ต้องการกรองใน words.txt แล้วลองข้อความด้วย /chatguard test' },
    cmds: ['/chatguard test <text>', '/chatguard reload'] },
  { id: 'worldtools', name: 'WorldTools', rep: 'WorldEdit', aka: 'we fawe fastasyncworldedit schematic build ไม้กายสิทธิ์ ขวาน แก้ไขโลก sculpt //brush //cut //cyl //drain //flip //hollow //move //overlay //pos1 //pos2 //redo //rotate //sphere //stack //walls /worldtools', cat: 'world', rel: ['blocklog'],
    th: 'เลือกพื้นที่ เติมหรือแทนที่บล็อก คัดลอกสิ่งก่อสร้าง วางและย้อนการแก้ไข',
    en: 'Select areas, fill or replace blocks, copy builds, paste them and undo edits.',
    tip: { en: 'Use //wand to select corners. Load both areas before //move. Use //undo and //redo to reverse or reapply changes.',
      th: 'ใช้ //wand เลือกมุม โหลดพื้นที่ต้นทางและปลายทางก่อนใช้ //move ถ้าต้องการย้อนหรือทำซ้ำใช้ //undo และ //redo' },
    cmds: ['//wand', '//pos1', '//pos2', '//set <block>', '//replace <from> <to>', '//copy', '//paste', '//move <distance> <direction>', '//undo', '//redo', '//cancel', '//schem list'] },
  { id: 'worldmap', name: 'WorldMap', rep: 'BlueMap / Dynmap / squaremap', aka: 'dynmap bluemap squaremap pl3xmap map web atlas', cat: 'world', extra: ['network.tcp.bind'], rel: ['pregen'],
    th: 'แผนที่โลก 2 มิติที่วาดเองตามที่ผู้เล่นเดินผ่าน เปิดดูสด ๆ ผ่านเว็บได้',
    en: 'A top-down map drawn as players explore, with a live web view.',
    tip: { en: 'Use /worldmap export for a single HTML file. The live viewer needs a reachable port.',
      th: 'ใช้ /worldmap export เพื่อบันทึกเป็นไฟล์ HTML เดียว ถ้าเปิดดูแบบสด ต้องมีพอร์ตที่ผู้ชมเข้าถึงได้' },
    cmds: ['/worldmap render', '/worldmap web <port>', '/worldmap export', '/worldmap status', '/worldmap reload'] },
  { id: 'pregen', name: 'Pregen', rep: 'Chunky', aka: 'chunky pregenerate pregen worldborder chunk generator สร้างโลก พรีเจน', cat: 'world', native: true, rel: ['worldmap'],
    th: 'สร้างชังก์ล่วงหน้าก่อนออกสำรวจ หยุดพักแล้วทำต่อได้แม้รีสตาร์ตเซิร์ฟ',
    en: 'Generate chunks ahead of exploration. Pause and resume even after a server restart.',
    tip: { en: 'Only for Linux x86-64 with Pumpkin 0.2.2+26.3-26.60. This native library runs outside the WASM sandbox and needs no WASM permissions.',
      th: 'ใช้เฉพาะ Linux x86-64 กับ Pumpkin 0.2.2+26.3-26.60 ตัวนี้เป็น native ทำงานนอก sandbox จึงไม่ต้องตั้งสิทธิ์ WASM' },
    cmds: ['/pregen start', '/pregen pause', '/pregen continue', '/pregen radius <radius>', '/pregen progress', '/chunky'] },
  { id: 'imagemap', name: 'ImageMap', rep: 'ImageOnMap', aka: 'imageonmap image map poster picture', cat: 'world', extra: NET,
    th: 'เปลี่ยนรูปจากลิงก์เป็นแผนที่ติดผนัง ทำโปสเตอร์หลายแผ่นได้',
    en: 'Turns an image link into wall maps and posters made of several maps.',
    tip: { en: 'Add a size such as 2x2 after the image URL to make a poster from several maps.',
      th: 'ใส่ขนาด เช่น 2x2 หลังลิงก์รูปเพื่อทำโปสเตอร์จากแผนที่หลายแผ่น' },
    cmds: ['/tomap <link> 2x2', '/imagemap list', '/imagemap get <name>'] },
  { id: 'tablist', name: 'TabList', rep: 'TAB', aka: 'tab nametag scoreboard sidebar header footer roster', cat: 'look', rel: ['perms', 'placeholders'],
    th: 'ปรับรายชื่อผู้เล่นด้วยหัวและท้ายแบบเคลื่อนไหว คำนำหน้าตามกลุ่ม และกระดานข้างจอ',
    en: 'Style the player list with animated headers and footers, group prefixes and a sidebar.',
    tip: { en: 'Assign a group with the tablist:group.<name> permission. Reload TabList after editing its config.',
      th: 'กำหนดกลุ่มด้วยสิทธิ์ tablist:group.<name> หลังแก้ไฟล์ตั้งค่าให้ใช้ /tablist reload' },
    cmds: ['/tablist reload'] },
  { id: 'motd', name: 'Motd', rep: 'MiniMOTD / Maintenance', aka: 'minimotd maintenance serverlistplus motd marquee', cat: 'look',
    th: 'ข้อความหน้ารายการเซิร์ฟสลับได้หลายแบบ และโหมดปิดปรับปรุง',
    en: 'Rotating server list messages and a maintenance mode.',
    tip: { en: 'Check the current maintenance status with /maintenance status. You can set a duration like 30m when enabling maintenance.',
      th: 'เช็กสถานะด้วย /maintenance status และกำหนดเวลาเมื่อเปิดโหมดปรับปรุงได้ เช่น 30m' },
    cmds: ['/maintenance status', '/maintenance on 30m', '/maintenance off', '/maintenance add <player>', '/maintenance reload'] },
  { id: 'skins', name: 'Skins', rep: 'SkinsRestorer', aka: 'skinsrestorer skin offline', cat: 'look', extra: NET, rel: ['login'],
    th: 'ตั้งสกินด้วยชื่อบัญชีหรือลิงก์รูปภาพบนเซิร์ฟ offline mode',
    en: 'Give players skins on offline-mode servers using an account name or an image URL.',
    tip: { en: 'Use a direct link to a PNG file for a custom skin. Add slim to use the narrow arm model.',
      th: 'ใช้ลิงก์ตรงของไฟล์ PNG สำหรับสกินที่ทำเอง เติม slim ท้ายคำสั่งสำหรับโมเดลแขนเล็ก' },
    cmds: ['/skin <account>', '/skin url <link>', '/skin clear', '/skin update'] },
  { id: 'resourcepack', name: 'ResourcePack', rep: 'Resource Pack Downloader / ForcePack', aka: 'forcepack resource pack texture rp', cat: 'look', extra: NET,
    th: 'ส่ง resource pack ให้ผู้เล่นตอนเข้าเกม ตั้งได้หลายชุด แยกตามโลก และบังคับให้รับได้',
    en: 'Send one or more resource packs on join. Choose different packs per world and require acceptance.',
    tip: { en: 'Players can use /rp to reload their pack. Server admins can also send a pack to a specific player.',
      th: 'ผู้เล่นพิมพ์ /rp เพื่อโหลดแพ็กใหม่ได้ ส่วนผู้ดูแลเลือกส่งให้ผู้เล่นเฉพาะคนได้' },
    cmds: ['/rp', '/rp list', '/rp send <player>', '/rp hash', '/rp reload'] },
  { id: 'customitems', name: 'CustomItems', rep: 'Oraxen / ItemsAdder / Nexo', aka: 'oraxen itemsadder nexo custom items model texture glyph /citems', cat: 'look', extra: ['network.tcp.bind'], rel: ['cosmetics', 'crops', 'furniture'],
    th: 'สร้างไอเทมจากไฟล์ตั้งค่าและรูปภาพ ทำ resource pack พร้อมสูตรคราฟต์ของเซิร์ฟ',
    en: 'Create items from images and config files, build a resource pack and add custom recipes.',
    tip: { en: 'The custom appearance is for Java clients. Configure pack.url or both pack.host and pack.port, then use /craft for custom recipes.',
      th: 'รูปลักษณ์ไอเทมใช้กับผู้เล่น Java ตั้ง pack.url หรือกำหนดทั้ง pack.host และ pack.port แล้วใช้ /craft สำหรับสูตรของเซิร์ฟ' },
    cmds: ['/craft', '/customitems', '/customitems give <player> <id>', '/customitems reload', '/customitems pack'] },
  { id: 'models', name: 'Models', rep: 'ModelEngine', aka: 'modelengine model engine meg bettermodel blockbench bbmodel animated /model', cat: 'look', extra: ['network.tcp.bind'], rel: ['cosmetics', 'mobs', 'npcs', 'pets', 'crops'],
    th: 'นำไฟล์ Blockbench มาทำโมเดลเคลื่อนไหว วางในโลก ใส่ให้ม็อบหรือสวมเองได้',
    en: 'Turn Blockbench files into animated models for scenery, creatures and wearable items.',
    tip: { en: 'Put .bbmodel files with embedded textures in the models/ subfolder and run /models reload. Set pack.url or pack.host and pack.port for players.',
      th: 'วางไฟล์ .bbmodel ที่ฝังรูปไว้แล้วในโฟลเดอร์ย่อย models/ แล้วใช้ /models reload ตั้ง pack.url หรือทั้ง pack.host และ pack.port เพื่อให้ผู้เล่นรับแพ็ก' },
    cmds: ['/models place <model>', '/models attach <model>', '/models wear <model>', '/models play <id> <animation>', '/models list', '/models reload'] },
  { id: 'cosmetics', name: 'Cosmetics', rep: 'HMCCosmetics', aka: 'hmccosmetics cosmetic cosmetics hat hats wardrobe backpack balloon /wardrobe', cat: 'look', rel: ['models', 'customitems'],
    th: 'ให้ผู้เล่นเลือกหมวก ของติดหลัง และของลอยตามตัวจากตู้เสื้อผ้า ต้องใช้ Models',
    en: 'Let players pick hats, back accessories and floating companions from a wardrobe. Requires Models.',
    tip: { en: 'Install Models to display accessories. Hats use the helmet slot and leave room for armor.',
      th: 'ติดตั้ง Models เพื่อแสดงของตกแต่ง หมวกใช้ช่องเดียวกับหมวกเกราะและจะหลีกให้เมื่อใส่เกราะ' },
    cmds: ['/cosmetics', '/cosmetics wear <id>', '/cosmetics remove all', '/cosmetics list'] },
  { id: 'furniture', name: 'Furniture', rep: 'ItemsAdder / Nexo furniture', aka: 'furniture itemsadder nexo oraxen chair table sit decoration', cat: 'look', rel: ['claims', 'regions', 'customitems', 'models'],
    th: 'วางเก้าอี้และเฟอร์นิเจอร์ ตั้งให้นั่งได้หรือเดินทะลุไม่ได้ ใช้ร่วมกับ Claims ได้',
    en: 'Place chairs and other furniture, set collision and let players sit down. Works with Claims.',
    tip: { en: 'Use a vanilla item or a CustomItems item to place furniture. Hit the furniture to pick it up again.',
      th: 'ใช้ไอเทมปกติหรือไอเทมจาก CustomItems เพื่อวางเฟอร์นิเจอร์ ตีเฟอร์นิเจอร์เพื่อเก็บกลับ' },
    cmds: ['/furniture give <player> <id>', '/furniture list', '/furniture info <id>', '/furniture reload'] },
  { id: 'npcs', name: 'Npcs', rep: 'Citizens', aka: 'citizens npc npcs znpcs fancynpcs villager dialog shopkeeper', cat: 'world', rel: ['models', 'quests'],
    th: 'สร้าง NPC ให้เดินตามเส้นทาง คลิกเพื่อคุย วาร์ปผู้เล่น หรือเสนอเควสต์',
    en: 'Create NPCs that walk routes, talk, teleport players or offer quests when clicked.',
    tip: { en: 'Dialog choices appear as chat buttons. Install Quests if you want an NPC to offer a quest.',
      th: 'ตัวเลือกบทสนทนาจะแสดงเป็นปุ่มในแชต ติดตั้ง Quests เพิ่มถ้าต้องการให้ NPC แจกเควสต์' },
    cmds: ['/npc create <id>', '/npc select <id>', '/npc type <creature>', '/npc model <model>', '/npc action list', '/npc path add', '/npc list'] },
  { id: 'mobs', name: 'Mobs', rep: 'MythicMobs', aka: 'mythicmobs mythic mobs boss custom mob spawner elitemobs /mob', cat: 'world', rel: ['models', 'customitems'],
    th: 'สร้างม็อบที่กำหนดค่าพลัง สกิล ของดรอป แถบเลือดบอสและจุดเกิดได้',
    en: 'Design creatures with custom stats, skills, drops, boss bars and spawn points.',
    tip: { en: 'Set up a spawner if you want the mob to return after a restart. Models is optional for custom appearances.',
      th: 'สร้างจุดเกิดถ้าต้องการให้ม็อบกลับมาหลังรีสตาร์ต ติดตั้ง Models เพิ่มเมื่อต้องการกำหนดรูปร่างเอง' },
    cmds: ['/mobs spawn <mob>', '/mobs spawner add <name> <mob>', '/mobs list', '/mobs near', '/mobs reload'] },
  { id: 'jobs', name: 'Jobs', rep: 'Jobs Reborn', aka: 'jobs jobsreborn job work money income อาชีพ รายได้', cat: 'play', rel: ['basics'],
    th: 'ให้ผู้เล่นทำอาชีพ เช่น ขุดแร่ ตกปลา และคราฟต์ของ เพื่อรับเงินกับ XP ตามเลเวล',
    en: 'Reward mining, fishing, crafting and other jobs with money and XP as players level up.',
    tip: { en: 'Install Basics for money payouts. Earnings are grouped and paid every few seconds.',
      th: 'ติดตั้ง Basics เพื่อจ่ายเงินค่าอาชีพ ระบบรวมยอดแล้วจ่ายทุกไม่กี่วินาที' },
    cmds: ['/jobs', '/jobs join <job>', '/jobs leave <job>', '/jobs stats', '/jobs top'] },
  { id: 'quests', name: 'Quests', rep: 'Quests / BetonQuest', aka: 'quests betonquest quest mission task daily', cat: 'play', rel: ['npcs', 'basics'],
    th: 'สร้างเควสต์ให้ทำภารกิจ คุยกับ NPC หรือส่งของ แล้วมอบรางวัลเป็นไอเทม เงิน หรือคำสั่ง',
    en: 'Build quests around tasks, NPC conversations or deliveries. Reward players with items, money or commands.',
    tip: { en: 'Use Basics for money rewards and Npcs to offer a quest through a character.',
      th: 'ใช้ Basics เพื่อให้รางวัลเป็นเงิน และใช้ Npcs เพื่อให้ผู้เล่นรับเควสต์จากตัวละคร' },
    cmds: ['/quests', '/quests accept <quest>', '/quests abandon <quest>', '/quests list'] },
  { id: 'skills', name: 'Skills', rep: 'mcMMO / AuraSkills', aka: 'mcmmo auraskills skill skills level rpg', cat: 'play',
    th: 'เก็บเลเวลทักษะเพื่อรับของดรอปสองเท่าและเพิ่มดาเมจ พร้อมดูอันดับผู้เล่น',
    en: 'Level up skills to earn double drops and extra damage. Compare progress on a leaderboard.',
    tip: { en: 'Bonus drops go straight to the player’s inventory. Bow kills do not count on Pumpkin 0.2.2.',
      th: 'ของดรอปพิเศษเข้ากระเป๋าผู้เล่นโดยตรง บน Pumpkin 0.2.2 การฆ่าด้วยธนูยังไม่นับแต้ม' },
    cmds: ['/skills', '/skills stats', '/skills top'] },
  { id: 'clans', name: 'Clans', rep: 'SimpleClans', aka: 'simpleclans clan clans guild party team factions', cat: 'play', rel: ['placeholders'],
    th: 'ตั้งแคลนพร้อมแท็ก ยศ คำเชิญ ห้องแชต จุดวาร์ปของแคลน และระบบป้องกันการตีพวกเดียวกัน',
    en: 'Create clans with tags, ranks, invitations, clan chat, a home and friendly-fire protection.',
    tip: { en: 'Players accept invitations from chat. Placeholders can display the clan tag using %clans_tag%.',
      th: 'ผู้เล่นกดรับคำเชิญจากแชตได้ ถ้ามี Placeholders ใช้ %clans_tag% เพื่อแสดงแท็กแคลน' },
    cmds: ['/clan create <tag> <name>', '/clan invite <player>', '/clan home', '/cc <message>', '/clan list'] },
  { id: 'market', name: 'Market', rep: 'AuctionHouse', aka: 'auctionhouse auction ah market trade playershop sell shop ร้านค้า ประมูล ซื้อขาย', cat: 'play', rel: ['basics'],
    th: 'ลงขายไอเทมให้ผู้เล่นคนอื่น รับเงินหลังหักภาษี และกดรับของที่หมดเวลาขายคืน',
    en: 'List items for other players to buy. Collect sales after tax and reclaim expired listings.',
    tip: { en: 'Install Basics for payments. Use /market box to collect expired listings.',
      th: 'ติดตั้ง Basics เพื่อรับและจ่ายเงิน ใช้ /market box เพื่อรับของที่หมดเวลาขายคืน' },
    cmds: ['/market', '/market sell <price> [amount]', '/market mine', '/market box', '/ah'] },
  { id: 'crates', name: 'Crates', rep: 'CrazyCrates', aka: 'crazycrates excellentcrates crate crates key lootbox gacha', cat: 'play',
    th: 'เปิดกล่องสุ่มด้วยกุญแจ ลุ้นของรางวัล และดูโอกาสได้แต่ละชิ้นก่อนเปิด',
    en: 'Open loot crates with keys, spin for a prize and preview the odds before opening.',
    tip: { en: 'Left-click a crate to check prizes and odds. Make room for the prize before using a key.',
      th: 'คลิกซ้ายที่กล่องเพื่อดูรางวัลและโอกาสได้รับ เตรียมช่องว่างสำหรับรางวัลก่อนใช้กุญแจ' },
    cmds: ['/crates set <crate>', '/crates key <player> <crate> <amount>', '/crates preview <crate>', '/crates list', '/crates reload'] },
  { id: 'rewards', name: 'Rewards', rep: 'DailyRewards / PlaytimeRewards', aka: 'dailyrewards playtimerewards daily reward rewards playtime streak login', cat: 'play', rel: ['basics'],
    th: 'แจกรางวัลตามวันเข้าเล่นต่อเนื่องและเวลาออนไลน์ พร้อมข้อความเตือนและปุ่มรับเมื่อเข้าเกม',
    en: 'Give daily streak and playtime rewards, with a reminder and a claim button on join.',
    tip: { en: 'Set rewards in rewards.toml. Missing a day resets the streak, and utc-offset determines when the day changes.',
      th: 'ตั้งรางวัลใน rewards.toml ถ้าขาดวันจะเริ่มนับใหม่ ตั้งเวลาเปลี่ยนวันด้วย utc-offset' },
    cmds: ['/daily', '/daily claim', '/daily playtime'] },
  { id: 'pets', name: 'Pets', rep: 'MyPet', aka: 'mypet pet pets companion mount ride /pet', cat: 'play', rel: ['models'],
    th: 'เรียกสัตว์เลี้ยงให้เดินตาม ตั้งชื่อ ขี่ และเปลี่ยนรูปลักษณ์ด้วย Models',
    en: 'Adopt a pet that follows you, give it a name and ride it. Add a custom look with Models.',
    tip: { en: 'Use /pets to choose a companion. A pet will teleport back if it falls too far behind.',
      th: 'พิมพ์ /pets เพื่อเลือกสัตว์เลี้ยง ถ้าตามไม่ทันและอยู่ไกลเกินไปจะวาร์ปกลับมาหา' },
    cmds: ['/pets', '/pets call <pet>', '/pets dismiss', '/pets name <name>'] },
  { id: 'graves', name: 'Graves', rep: 'GravesX', aka: 'gravesx graves grave death deathchest corpse /grave', cat: 'play',
    th: 'เก็บไอเทมไว้ในหลุมศพตรงจุดที่ตาย เมื่อกดรับคืนของจะกลับเข้าช่องเดิม',
    en: 'Keep items in a grave where a player dies. Recover them in their original slots.',
    tip: { en: 'Set public-minutes to control when others can open a grave, and expire-minutes for how long it remains.',
      th: 'ตั้ง public-minutes เพื่อกำหนดเวลาที่คนอื่นเปิดได้ และ expire-minutes เพื่อกำหนดอายุหลุมศพ' },
    cmds: ['/graves', '/graves list all', '/graves tp <id>', '/graves remove <id>'] },
  { id: 'veinminer', name: 'VeinMiner', rep: 'VeinMiner / TreeCapitator', aka: 'veinminer treecapitator timber treefeller vein ore mining', cat: 'play', rel: ['claims', 'regions'],
    th: 'ย่อแล้วใช้เครื่องมือที่ถูกชนิดเพื่อขุดแร่ทั้งสายหรือตัดต้นไม้ทั้งต้นในครั้งเดียว',
    en: 'Crouch with the right tool to mine a whole vein or cut down a tree in one go.',
    tip: { en: 'Extra blocks consume durability but do not trigger Jobs, Skills or BlockLog on Pumpkin 0.2.2.',
      th: 'บล็อกที่ขุดเพิ่มใช้ความทนทานของเครื่องมือ แต่บน Pumpkin 0.2.2 ระบบ Jobs, Skills และ BlockLog จะไม่นับบล็อกเหล่านั้น' },
    cmds: ['/veinminer', '/vm status', '/vm on', '/vm off'] },
  { id: 'crops', name: 'Crops', rep: 'CustomCrops', aka: 'customcrops crop crops farming farm plants garden seeds /crop', cat: 'play', rel: ['customitems', 'models', 'claims', 'regions'],
    th: 'ปลูกพืชที่กำหนดเองจากเมล็ด เก็บเกี่ยวแล้วปลูกซ้ำได้ ใช้ร่วมกับ CustomItems และ Models',
    en: 'Grow custom crops from seeds, harvest them and replant. Supports CustomItems and Models.',
    tip: { en: 'Bone meal speeds up growth. Harvests go into your inventory. Planting and harvesting respect Claims and Regions.',
      th: 'ใช้กระดูกป่นเร่งการเติบโต ผลผลิตจะเข้ากระเป๋าโดยตรง การปลูกและเก็บเกี่ยวตรวจสิทธิ์ทั้ง Claims และ Regions' },
    cmds: ['/crops list', '/crops info', '/crops near', '/crops reload'] },
  { id: 'monitor', name: 'Monitor', rep: 'spark', aka: 'spark tps lag profiler timings pulse /monitor', cat: 'ops',
    th: 'ดู TPS เวลาต่อ tick ค่า ping และจำนวน entity เพื่อหาสาเหตุที่เซิร์ฟช้า',
    en: 'Check TPS, tick time, player ping and entity counts to spot performance issues.',
    tip: { en: 'Operators can start with /spark health for an overview or /tps for a quick check.',
      th: 'ผู้ดูแลที่มีสิทธิ์ op ใช้ /spark health เพื่อดูภาพรวม หรือ /tps เพื่อดูค่า TPS อย่างรวดเร็ว' },
    cmds: ['/tps', '/spark health', '/spark entities', '/spark ping', '/spark profiler start 60', '/spark profiler stop'] },
  { id: 'cleaner', name: 'Cleaner', rep: 'ClearLag', aka: 'clearlag clearlagg lagg items mob limit sweep', cat: 'ops',
    th: 'ล้างของตกพื้นตามรอบเวลา เตือนก่อนล้าง และจำกัด mob ต่อ chunk',
    en: 'Clears dropped items on a schedule with a warning, and limits mobs per chunk.',
    tip: { en: 'Use /cleaner check to preview a clear. Occupied mounts, tamed cats and wolves are protected.',
      th: 'ใช้ /cleaner check ดูจำนวนที่จะลบก่อนล้าง ระบบจะเว้นพาหนะที่มีคนนั่ง รวมถึงแมวและหมาป่าที่เชื่องแล้ว' },
    cmds: ['/cleaner check', '/cleaner next', '/cleaner now', '/lagg'] },
  { id: 'discordlink', name: 'DiscordLink', rep: 'DiscordSRV', aka: 'discordsrv discord chat webhook bridge herald', cat: 'ops', extra: NET, rel: ['basics'],
    th: 'เชื่อมแชตเกมกับห้อง Discord สองทางด้วยบอท หรือส่งข้อความไป Discord ผ่าน webhook',
    en: 'Bridge game chat and a Discord channel using a bot, or post to Discord with a webhook.',
    tip: { en: 'Configure webhook-url for outgoing messages, or bot-token and channel-id for two-way chat.',
      th: 'ตั้ง webhook-url สำหรับส่งข้อความออก หรือตั้ง bot-token และ channel-id เพื่อคุยได้สองทาง' },
    cmds: ['/discord', '/discordlink status', '/discordlink test', '/discordlink reload'] },
  { id: 'scripts', name: 'Scripts', rep: 'Skript', aka: 'skript sk script denizen custom command quill /scripts', cat: 'ops', rel: ['basics', 'login'],
    th: 'เขียนสคริปต์ .sk เพื่อสร้างคำสั่ง จัดการอีเวนต์ ใช้ตัวแปรและทำเมนูหีบ',
    en: 'Write .sk scripts for custom commands, events, variables and chest menus.',
    tip: { en: 'Use /sk reload all after editing. If there is an error, the working scripts keep running until the files are fixed.',
      th: 'หลังแก้ไฟล์ใช้ /sk reload all หากพบข้อผิดพลาด สคริปต์ชุดเดิมจะทำงานต่อระหว่างที่แก้ไฟล์' },
    cmds: ['/sk list', '/sk reload <name>', '/sk reload all', '/sk enable <name>', '/sk disable <name>'] },
  { id: 'waypoints', name: 'Waypoints', rep: 'SetWaypoints', aka: 'waypoint gps compass coordinates หมุด เข็มทิศ /wp /waypoints', cat: 'world', rel: ['playerwarps', 'worldmap'],
    th: 'บันทึกพิกัดส่วนตัว ดูทิศและระยะทางเหนือแถบไอเทม หรือส่งคำเชิญให้เพื่อนบันทึกจุดเดียวกัน',
    en: 'Save private locations, follow a direction and distance indicator or invite a friend to copy a point.',
    tip: { en: 'Invitations last 60 seconds by default. The recipient can choose a new name. Tracking does not teleport you.',
      th: 'คำเชิญมีอายุ 60 วินาที ผู้รับเลือกชื่อใหม่ได้ ระบบนำทางให้เดินไปเอง' },
    cmds: ['/wp set <name>', '/wp list', '/wp show <name>', '/wp track <name>', '/wp stop', '/wp share <name> <player>', '/wp accept [name]', '/wp decline', '/wp delete <name>'] },
  { id: 'playerwarps', name: 'PlayerWarps', rep: 'PlayerWarps', aka: 'warp teleport pwarps วาร์ปผู้เล่น ท่องเที่ยว /pwarp /pw /playerwarps', cat: 'world', rel: ['waypoints', 'portals', 'claims', 'regions'],
    th: 'ให้ผู้เล่นสร้างจุดวาร์ปสาธารณะของตัวเอง เลือกจุดโปรด และตรวจพื้นที่ลงจอดก่อนเดินทาง',
    en: 'Let players publish their own destinations, keep favourites and visit a checked landing spot.',
    tip: { en: 'Each player starts with three slots. Stand still for two seconds. The destination must be loaded and accessible.',
      th: 'ค่าเริ่มต้นสร้างได้คนละ 3 จุด ยืนนิ่ง 2 วินาทีเพื่อวาร์ป ปลายทางต้องโหลดอยู่และอนุญาตให้เข้า' },
    cmds: ['/pw set <name>', '/pw list', '/pw visit <name>', '/pw mine', '/pw favorite <name>', '/pw favorites', '/pw cancel', '/pw delete <name>'] },
  { id: 'portals', name: 'Portals', rep: 'AdvancedPortals', aka: 'gate warp teleport ประตู วาร์ป /portal /portals', cat: 'world', rel: ['playerwarps', 'regions', 'claims'],
    th: 'กำหนดพื้นที่ประตูและทางออกให้ผู้เล่นเดินผ่าน ตรวจปลายทางและกันวาร์ปวน',
    en: 'Build walk-through gates with checked exits and a delay to prevent teleport loops.',
    tip: { en: 'As an admin, mark opposite corners with pos1 and pos2, then stand at a loaded, safe exit and run create.',
      th: 'ผู้ดูแลยืนที่มุมตรงข้ามสองมุมเพื่อเลือกพื้นที่ จากนั้นไปยืนตรงทางออกแล้วสร้างประตู' },
    cmds: ['/portal list', '/portal info <name>', '/portal pos1', '/portal pos2', '/portal create <name>', '/portal exit <name>', '/portal disable <name>', '/portal enable <name>', '/portal delete <name>'] },
  { id: 'parkour', name: 'Parkour', rep: 'Parkour', aka: 'jump checkpoints race minigame วิ่ง จับเวลา /parkour', cat: 'play', rel: ['leaderboards', 'portals'],
    th: 'สร้างสนามกระโดด บันทึกเวลาที่ดีที่สุดและดูอันดับรายสนาม ผู้เล่นต้องผ่านจุดตรวจตามลำดับ',
    en: 'Build timed courses with ordered checkpoints, personal bests and a leaderboard for each course.',
    tip: { en: 'Admins mark the start, checkpoints and finish. Start on the first block in survival or adventure mode.',
      th: 'ผู้ดูแลกำหนดจุดเริ่ม จุดตรวจ และเส้นชัย ผู้เล่นยืนที่จุดเริ่มในโหมดเอาชีวิตรอดหรือผจญภัย' },
    cmds: ['/parkour list', '/parkour info <name>', '/parkour start <name>', '/parkour stop', '/parkour top <name>', '/parkour create <name>', '/parkour checkpoint', '/parkour finish'] },
  { id: 'sleepvote', name: 'SleepVote', rep: 'Harbor/BetterSleeping', aka: 'sleep nightskip day night weather rain กลางคืน นอน ฝน /sleepvote /nightskip', cat: 'world', rel: ['polls', 'basics'],
    th: 'โหวตให้เช้าหรือหยุดฝน นับเฉพาะผู้มีสิทธิ์ในโลกหลักที่ไม่ได้อยู่ในโหมดผู้ชม',
    en: 'Vote to skip night or clear bad weather. Only eligible non-spectators in the overworld count.',
    tip: { en: 'By default, half of eligible players must agree within two minutes, rounded up.',
      th: 'ค่าเริ่มต้นต้องได้ครึ่งหนึ่งของผู้เล่นที่มีสิทธิ์ ปัดขึ้น และหมดเวลาใน 2 นาที' },
    cmds: ['/sleepvote status', '/sleepvote night', '/sleepvote clear', '/sleepvote cancel'] },
  { id: 'polls', name: 'Polls', rep: 'ServerPolls', aka: 'survey vote ballot โหวต แบบสอบถาม /poll /polls', cat: 'ops', rel: ['sleepvote', 'chatgames'],
    th: 'ตั้งคำถามและตัวเลือกให้คนในเซิร์ฟโหวตคนละหนึ่งเสียง ปิดโพลแล้วดูผลรวมได้',
    en: 'Run timed multiple-choice polls. Each player gets one ballot. Totals appear after the poll closes.',
    tip: { en: 'Admins give the duration in seconds, then separate the question and options with |.',
      th: 'ผู้ดูแลระบุเวลาเป็นวินาที แล้วใช้ | คั่นคำถามและแต่ละตัวเลือก' },
    cmds: ['/poll create 60 Next map? | Forest | Beach', '/poll status', '/poll vote 1', '/poll results', '/poll close'] },
  { id: 'reports', name: 'Reports', rep: 'AdvancedReports', aka: 'ticket report staff ร้องเรียน แจ้งผู้เล่น /report /reports', cat: 'guard', rel: ['blocklog', 'chatguard'],
    th: 'แจ้งปัญหาถึงทีมงาน ติดตามเรื่องของตัวเอง ผู้ดูแลรับเรื่อง บันทึกผล และดูประวัติได้',
    en: 'Send reports to staff and track your own tickets. Staff can take, resolve and review cases.',
    tip: { en: 'Case details and staff notes are restricted in game. Server logs may contain commands. Leave out sensitive information.',
      th: 'รายละเอียดและบันทึกทีมงานจำกัดสิทธิ์ในเกม คอนโซลเซิร์ฟเวอร์อาจบันทึกคำสั่ง หลีกเลี่ยงข้อมูลลับ' },
    cmds: ['/report <player> <reason>', '/report mine', '/reports list', '/reports take <id>', '/reports show <id>', '/reports close <id> <note>', '/reports history'] },
  { id: 'chatgames', name: 'ChatGames', rep: 'ChatGames', aka: 'chat games maths words minigame คณิตศาสตร์ เกมแชต /chatgame /chatgames', cat: 'play', rel: ['leaderboards', 'polls'],
    th: 'เปิดเกมคิดเลขและพิมพ์คำในแชต ให้คะแนนคนตอบถูกคนแรกและจัดอันดับข้ามรอบ',
    en: 'Host maths and word games in chat. The first correct answer wins a point on the persistent scoreboard.',
    tip: { en: 'Staff start rounds manually by default. Set interval-seconds to a supported positive value for automatic rounds.',
      th: 'ผู้ดูแลเริ่มรอบเองได้ ตั้ง interval-seconds ให้มากกว่า 0 เพื่อเปิดรอบอัตโนมัติ' },
    cmds: ['/chatgame status', '/chatgame answer <answer>', '/chatgame top', '/chatgame start math', '/chatgame start word', '/chatgame stop'] },
  { id: 'leaderboards', name: 'Leaderboards', rep: 'ajLeaderboards', aka: 'stats top rank scoreboard อันดับ สถิติ /leaderboard /lb /leaderboards', cat: 'play', rel: ['placeholders', 'tablist', 'parkour'],
    th: 'จัดอันดับจากสถิติในเกม ทั้งเวลาเล่น การกำจัดมอนสเตอร์และผู้เล่น การตาย กระโดด และระยะเดิน',
    en: 'Rank players by play time, mob and player kills, deaths, jumps and distance walked.',
    tip: { en: 'Use /lb me for your own stats. Display %leaderboards_time% with compatible Placeholders integrations.',
      th: 'ใช้ /lb me ดูสถิติตัวเอง หรือใช้ %leaderboards_time% ในปลั๊กอินที่รองรับ Placeholders' },
    cmds: ['/lb list', '/lb me', '/lb player <name>', '/lb top time', '/lb top mobs', '/lb top kills', '/lb top deaths', '/lb top jumps', '/lb top walk'] },
  { id: 'menus', name: 'Menus', rep: 'DeluxeMenus', aka: 'gui chest commands links inventory ปุ่ม เมนู /menu /menus', cat: 'look', rel: ['scripts', 'basics'],
    th: 'จัดไอคอนในเมนูช่องเก็บของ เปิดลิงก์ HTTPS หรือเรียกคำสั่งที่อนุญาตด้วยสิทธิ์ของผู้เล่น',
    en: 'Design inventory menus with clickable HTTPS links and shortcuts that run with the clicking player’s permissions.',
    tip: { en: 'List allowed command names under allowed-commands in config.toml. Menu clicks never run as the console.',
      th: 'กำหนดชื่อคำสั่งที่อนุญาตใน allowed-commands แล้วจัดปุ่มใน config.toml เมนูไม่ใช้สิทธิ์คอนโซล' },
    cmds: ['/menu', '/menu list', '/menu <name>', '/menu reload'] },
  { id: 'pvpcontrol', name: 'PvPControl', rep: 'PvPManager', aka: 'combat pvp toggle duel ป้องกัน ต่อสู้ /pvp /pvpcontrol', cat: 'guard', rel: ['regions', 'clans', 'playerwarps'],
    th: 'ให้ผู้เล่นเลือกเปิด PvP ทั้งสองฝ่ายก่อนตีโดยตรง และล็อกการสลับระหว่างต่อสู้',
    en: 'Require both players to opt into direct PvP hits. Lock changes while they are in combat.',
    tip: { en: 'PvP starts off. A hit locks switching for 20 seconds by default. Projectiles and traps are outside this direct-hit check.',
      th: 'ค่าเริ่มต้นปิด PvP และล็อก 20 วินาทีหลังปะทะ คุมเฉพาะการตีโดยตรง ไม่ครอบคลุมลูกธนูหรือกับดัก' },
    cmds: ['/pvp status', '/pvp on', '/pvp off', '/pvp status <player>'] },
  { id: 'trade', name: 'Trade', rep: 'TradeSystem', aka: 'trading exchange item swap แลกเปลี่ยน ของ /trade', cat: 'play', rel: ['vaults', 'market', 'pvpcontrol'],
    th: 'แลกของในมือกับผู้เล่นใกล้ตัว ดูรายการก่อนยืนยันทั้งคู่ ยกเลิกถ้าของเปลี่ยน',
    en: 'Swap held stacks with a nearby player. Both players preview and confirm the deal. A changed offer cancels it.',
    tip: { en: 'Hold the entire stack you want to trade. Only unmodified items are accepted. Both players confirm the same trade number.',
      th: 'แลกทีละกองเต็มที่ถืออยู่ รับเฉพาะไอเทมปกติที่ไม่มีข้อมูลพิเศษ ทั้งคู่ใช้เลขยืนยันเดียวกัน' },
    cmds: ['/trade <player>', '/trade accept', '/trade status', '/trade confirm <id>', '/trade cancel'] },
  { id: 'vaults', name: 'Vaults', rep: 'PlayerVaultsX', aka: 'player vault storage pv chest คลัง เก็บของ กระเป๋า /vault /pv /vaults', cat: 'play', rel: ['trade', 'graves'],
    th: 'เก็บของส่วนตัวได้ 27 ช่องตามค่าเริ่มต้น ฝากทั้งกองที่ถือและถอนตามหมายเลขช่อง',
    en: 'Store whole stacks in a personal vault with 27 slots by default. Withdraw by slot number.',
    tip: { en: 'Only unmodified stacks are accepted. Leave one inventory slot free to withdraw. Include world player data in backups.',
      th: 'รับเฉพาะของปกติที่ไม่มีข้อมูลพิเศษ ต้องมีช่องว่างในกระเป๋าก่อนถอน สำรองข้อมูลผู้เล่นในโลกด้วย' },
    cmds: ['/vault deposit', '/pv list', '/pv deposit <slot>', '/pv withdraw <slot>'] },
  { id: 'redeem', name: 'Redeem', rep: 'RedeemCodes', aka: 'promo coupons gifts rewards แต้ม โค้ด แจกของ /redeem', cat: 'play', rel: ['basics', 'rewards', 'voting'],
    th: 'จัดแคมเปญโค้ดรางวัล ตั้งวันหมดอายุ จำนวนใช้รวมและต่อคน รับแต้ม หรือเพิ่มเงินผ่าน Basics',
    en: 'Run reward campaigns with expiry dates, global limits and per-player quotas. Award points or optional Basics money.',
    tip: { en: 'Replace the disabled example before enabling a campaign. Coins need Basics 0.12 or later. Commands can appear in server logs.',
      th: 'เปลี่ยนโค้ดตัวอย่างและเปิดแคมเปญก่อนใช้ เงินรางวัลต้องมี Basics 0.12 ขึ้นไป หลีกเลี่ยงการใช้ข้อมูลลับเป็นโค้ด' },
    cmds: ['/redeem <code>', '/redeem status', '/redeem claim', '/redeem reload'] },
  { id: 'voting', name: 'Voting', rep: 'VotingPlugin/NuVotifier', aka: 'votifier vote links ranking rewards โหวตเว็บ โหวตเซิร์ฟ /vote /voting', cat: 'ops', extra: ['network.tcp.bind'], rel: ['basics', 'redeem', 'leaderboards'],
    th: 'แสดงเว็บโหวต นับผลที่ยืนยันผ่าน NuVotifier v2 หรือคอนโซล ดูอันดับและรับเงินผ่าน Basics',
    en: 'Share voting links, count votes confirmed by NuVotifier v2 or the console, and track rankings and rewards.',
    tip: { en: 'External votes are off by default. Configure a site, an allocated extra TCP port and a private token. Coins need Basics 0.12 or later.',
      th: 'เริ่มต้นปิดรับจากภายนอก ตั้งเว็บ พอร์ต TCP ที่จัดสรรเพิ่ม และโทเคนใน config.toml เงินรางวัลต้องมี Basics 0.12 ขึ้นไป' },
    cmds: ['/vote list', '/vote status', '/vote top', '/vote claim', '/vote reload'] },
];

const CATS = [
  { id: 'all', th: 'ทั้งหมด', en: 'All' },
  { id: 'core', th: 'พื้นฐาน', en: 'Core' },
  { id: 'guard', th: 'ป้องกัน', en: 'Protection' },
  { id: 'world', th: 'โลก', en: 'World' },
  { id: 'look', th: 'หน้าตา', en: 'Looks' },
  { id: 'play', th: 'เกมเพลย์', en: 'Gameplay' },
  { id: 'ops', th: 'ดูแลเซิร์ฟ', en: 'Operations' },
];

// The English labels live in the HTML. Only text created by JS needs both entries here.
const TEXT = {
  en: {
    more: 'Details', remove: 'Remove from saved', save: 'Save plugin',
    placeholder: 'Search plugins or commands',
    result: (n, total) => `Showing ${n} of ${total} plugins`,
    show_all: (n) => `Show all ${n} plugins`, show_less: 'Show fewer plugins',
    no_match: 'No plugins found', no_match_help: 'Try another name or command, or clear your filters.',
    no_saved: 'No saved plugins yet', no_saved_help: 'Use the bookmark on a plugin to add it to this list.',
    saved_here: 'Saved in this browser only.', session_only: 'Storage is unavailable. Changes last only in this tab.',
    permissions_hint: (n) => `Copy settings for ${n} visible WASM ${n === 1 ? 'plugin' : 'plugins'}.`,
    no_native_config: 'Pregen needs no WASM permissions.',
    saved_copied: 'WASM permissions copied', commands_copied: 'Command copied',
    link_copied: 'Plugin link copied', toml_copied: 'Permissions copied',
    copy_command: 'Copy command', rel_less: 'Show fewer versions',
    ticker_resume: 'Resume scrolling', console_pause: 'Pause example', console_resume: 'Resume example',
  },
  th: {
    skip: 'ข้ามไปดูปลั๊กอิน', nav_label: 'เมนูหลัก', nav_plugins: 'ปลั๊กอิน', nav_dl: 'ดาวน์โหลด',
    nav_install: 'วิธีติดตั้ง', nav_faq: 'คำถามที่พบบ่อย', language: 'ภาษา', menu: 'เมนู',
    notice: 'รุ่นใหม่', news_new: 'มาใหม่', news_link: 'ดูสิ่งที่เปลี่ยน', dismiss: 'ปิดข่าวรุ่นใหม่',
    h1a: 'เรามี', h1b: 'Plugins', h1c: 'สำหรับ <em>PumpkinMC</em>', h1d: 'เขียนด้วย Rust',
    lede: 'ค้นหาปลั๊กอินสำหรับ Pumpkin ด้วยชื่อที่เคยใช้บน Paper หรือคำสั่งในเกม ดาวน์โหลดฟรีได้ทั้งรายตัวและทั้งชุด',
    cta_zip: 'ดาวน์โหลดทั้งชุด', cta_browse: 'ดูปลั๊กอิน',
    showcase: 'ทางลัดไปยังปลั๊กอิน', ticker_left: 'เลื่อนไปทางซ้าย', ticker_right: 'เลื่อนไปทางขวา', ticker_pause: 'หยุดเลื่อนชั่วคราว', ticker_resume: 'เลื่อนต่อ',
    shelf_title: 'รวมปลั๊กอิน', q_label: 'ค้นชื่อปลั๊กอิน คำสั่ง หรือชื่อจาก Paper', clear: 'ล้างคำค้น',
    categories: 'กรองตามหมวด', saved: 'ที่บันทึก', save: 'บันทึกปลั๊กอิน',
    remove: 'เอาออกจากที่บันทึก', samples: 'เคยใช้ตัวไหนบน Paper?',
    reset: 'ล้างตัวกรอง', saved_config: 'คัดลอกสิทธิ์ WASM', none_reset: 'ดูปลั๊กอินทั้งหมด',
    placeholder: 'ค้นหาปลั๊กอินหรือคำสั่ง', result: (n, total) => `แสดง ${n} จาก ${total} ปลั๊กอิน`,
    show_all: (n) => `ดูทั้งหมด ${n} ปลั๊กอิน`, show_less: 'ย่อรายการปลั๊กอิน',
    no_match: 'ไม่พบปลั๊กอิน', no_match_help: 'ลองค้นด้วยชื่อหรือคำสั่งอื่น หรือล้างตัวกรองแล้วค้นใหม่',
    no_saved: 'ยังไม่มีปลั๊กอินที่บันทึก', no_saved_help: 'กดที่รูปบุ๊กมาร์กบนปลั๊กอินเพื่อเก็บไว้ดูที่นี่',
    saved_here: 'เก็บรายการไว้ในเบราว์เซอร์นี้เท่านั้น', session_only: 'บันทึกลงเครื่องไม่ได้ รายการที่แก้จะอยู่จนกว่าจะปิดหรือโหลดแท็บใหม่',
    permissions_hint: (n) => `คัดลอกสิทธิ์ของ WASM ${n} ตัวที่แสดงอยู่ได้พร้อมกัน`,
    no_native_config: 'Pregen ไม่ต้องตั้งสิทธิ์ WASM',
    rel_title: 'ดาวน์โหลดและประวัติรุ่น', rel_latest: 'รุ่นล่าสุด',
    rel_package: 'ในชุดมีปลั๊กอิน WASM 51 ตัว, Pregen สำหรับ Linux x86-64, ไฟล์ <code>pumpkin.toml.example</code> และค่า checksum',
    rel_zip: 'ดาวน์โหลด ZIP', rel_github: 'ดูรุ่นนี้บน GitHub', feed: 'ติดตามรุ่นใหม่ (Atom)',
    older: 'รุ่นก่อนหน้า', rel_more: 'ดูทุกรุ่น', rel_less: 'ย่อประวัติรุ่น', follow_gh: 'ติดตามรุ่นใหม่บน GitHub',
    install_title: 'วิธีติดตั้ง', methods: 'เลือกวิธีติดตั้ง', way_self: 'เซิร์ฟของคุณเอง', way_mcsv: 'แผง MCSV',
    self_a: 'ดาวน์โหลดรายตัวจากรายการ หรือแตกไฟล์ ZIP แล้ววางเฉพาะไฟล์ปลั๊กอินที่ต้องการใน <code>plugins/</code>',
    self_b: 'คัดลอกสิทธิ์ของ WASM แต่ละตัวลงใน <code>pumpkin.toml</code> ถ้ามีหัวข้อนั้นอยู่แล้ว ให้แก้ของเดิมเพื่อไม่ให้ซ้ำ',
    self_c: 'รีสตาร์ต Pumpkin แล้วดูข้อความ <code>Loaded &lt;id&gt;</code> ในคอนโซล ไฟล์ตั้งค่าของแต่ละตัวอยู่ใน <code>plugins/data/&lt;id&gt;/</code>',
    install_doc: 'อ่านคู่มือติดตั้งฉบับเต็ม',
    mcsv_a: 'เปิดหน้าเซิร์ฟ Pumpkin บน MCSV แล้วเข้าเมนู <b>ปลั๊กอิน</b>',
    mcsv_b: 'เลือกปลั๊กอินแล้วกด <b>ติดตั้ง</b> หรือบอก AI ในหน้าเซิร์ฟให้ติดตั้งให้',
    mcsv_c: 'รีสตาร์ตเซิร์ฟหนึ่งครั้ง MCSV ตั้งค่าสิทธิ์ให้ และตรวจรุ่นใหม่ทุกครั้งที่เปิดเซิร์ฟ',
    mcsv_link: 'เปิด MCSV', console_title: 'ตัวอย่างตอนเปิดเซิร์ฟ', replay: 'เล่นตัวอย่างอีกครั้ง',
    log_label: 'ข้อความตัวอย่างในคอนโซล', console_pause: 'พักตัวอย่าง', console_resume: 'เล่นตัวอย่างต่อ', console_hint: 'กดชื่อปลั๊กอินเพื่อดูรายละเอียดได้',
    faq_title: 'คำถามที่พบบ่อย', faq_build: 'ต้องใช้เซิร์ฟเวอร์รุ่นไหน?',
    answer_build: 'ชุดนี้ยังเป็นรุ่นก่อน 1.0 พัฒนาสำหรับ Pumpkin <code>0.2.2+26.3-26.60</code> บน Minecraft 26.3 ปลั๊กอิน WASM 51 ตัวทำงานใน sandbox ของ Pumpkin ส่วน Pregen เป็น native สำหรับ Linux x86-64 และต้องใช้ Pumpkin ตรงรุ่นนี้เท่านั้น',
    faq_paper: 'ใช้ปลั๊กอินเดิมจาก Paper หรือ Spigot ได้ไหม?',
    answer_paper: 'Pumpkin โหลดไฟล์ <code>.jar</code> จาก Paper หรือ Spigot ไม่ได้ ลองค้นชื่อปลั๊กอินเดิมเพื่อดูตัวที่เขียนด้วย Rust สำหรับงานคล้ายกัน คำสั่ง ความสามารถ และไฟล์ตั้งค่าอาจต่างกัน',
    faq_permissions: 'ทำไม Pumpkin ถามเรื่องสิทธิ์ทุกครั้งที่เปิดเซิร์ฟ?',
    answer_permissions: 'ต้องกำหนดสิทธิ์ให้ WASM แต่ละตัวใน <code>pumpkin.toml</code> เปิดรายละเอียดปลั๊กอินเพื่อคัดลอกสิทธิ์ หรือบันทึกหลายตัวแล้วคัดลอกพร้อมกันจากรายการที่บันทึก ตรวจสิทธิ์ที่ขอก่อนนำไปใช้',
    faq_lang: 'เปลี่ยนภาษาในเกมอย่างไร?',
    answer_lang: 'ข้อความของปลั๊กอินเริ่มต้นเป็นภาษาไทย ถ้าต้องการภาษาอังกฤษให้ตั้ง <code>language = "en"</code> ใน <code>plugins/data/&lt;id&gt;/config.toml</code> ของแต่ละตัว ปุ่มภาษาบนเว็บมีผลเฉพาะหน้านี้',
    faq_editor: 'ทำไม /lp editor ต้องใช้บริการเสริม?',
    answer_editor: 'MCSV มีบริการแก้สิทธิ์ผ่านเว็บให้เซิร์ฟที่เช่าไว้ ถ้าโหลด Perms ไปลงเอง ต้องมีบริการ editor และตั้ง <code>editor-url</code> ในไฟล์ตั้งค่า หรือใช้คำสั่ง <code>/lp</code> จัดการสิทธิ์ได้ครบโดยไม่ต้องเปิดเว็บ',
    faq_tab: 'ทำไมไม่มีคำแนะนำตอนพิมพ์คำสั่ง?',
    answer_tab: 'ปลั๊กอิน WASM ชุดนี้ปิดคำแนะนำพารามิเตอร์ไว้ เพราะมีปัญหาทำให้เซิร์ฟล่มเมื่อพิมพ์ในคอนโซลบน Pumpkin 0.2.2 คัดลอกคำสั่งจากหน้ารายละเอียดได้ แล้วแทนค่าตัวอย่าง เช่น <code>&lt;name&gt;</code> ก่อนใช้',
    made: 'พัฒนาโดย', license: 'สัญญาอนุญาต MIT', font_license: 'สัญญาอนุญาตฟอนต์', back: 'กลับขึ้นด้านบน',
    disclaimer: 'ชื่ออย่าง LuckPerms และ WorldEdit เป็นของแต่ละโครงการ เราใช้ชื่อเหล่านี้เพื่ออธิบายงานที่คล้ายกันเท่านั้น ไม่มีความเกี่ยวข้องกับโครงการต้นฉบับ',
    more: 'รายละเอียด', previous: 'ปลั๊กอินก่อนหน้า', next: 'ปลั๊กอินถัดไป', copy_link: 'คัดลอกลิงก์',
    close: 'ปิด', rep: 'ใช้งานคล้าย', dl_one: 'ดาวน์โหลด', works_with: 'ใช้ร่วมกับ', cmds: 'คำสั่งหลัก',
    cmd_hint: 'กดคำสั่งเพื่อคัดลอก แล้วแทนค่าในเครื่องหมาย < > ก่อนใช้', toml: 'สิทธิ์ใน sandbox',
    settings: 'ไฟล์ตั้งค่า', copy: 'คัดลอก', copy_blocked: 'คัดลอกด้วยตัวเอง', manual_hint: 'เบราว์เซอร์ไม่อนุญาตให้เข้าถึงคลิปบอร์ด เลือกและคัดลอกข้อความด้านล่างได้เลย',
    copy_command: 'คัดลอกคำสั่ง', link_copied: 'คัดลอกลิงก์แล้ว',
    commands_copied: 'คัดลอกคำสั่งแล้ว', toml_copied: 'คัดลอกสิทธิ์แล้ว', saved_copied: 'คัดลอกสิทธิ์ WASM แล้ว',
  },
};

// Catalog logic uses only bundled release data. A command search keeps its slash
// so, for example, /co is not a text match for Cosmetics or economy.
const byId = new Map(PLUGINS.map(p => [p.id, p]));
const plain = value => value.normalize('NFKC').toLowerCase().replace(/[^a-z0-9ก-๙]/g, '');
const index = PLUGINS.map(p => ({
  plugin: p,
  names: [p.name, p.id, fileOf(p), ...p.rep.split('/')].map(plain),
  aliases: p.aka.split(' ').map(plain),
  commands: [...p.cmds, ...p.aka.split(' ').filter(a => a.startsWith('/'))].map(x => x.toLowerCase()),
  words: [p.name, p.rep, p.aka, p.en, p.th, p.native ? 'native linux' : 'wasm', ...p.cmds].map(plain),
}));

function search(value) {
  let raw = value.trim().toLowerCase().replace(/\s+/g, ' ');
  // Accept file paths copied from an old plugins folder, including versioned JARs.
  if (/\.(jar|wasm|so)$/.test(raw)) {
    raw = raw.split(/[\\/]/).pop();
    if (raw.endsWith('.jar')) {
      raw = raw.slice(0, -4).replace(/[-_ ]v?\d.*$/, '').replace(/[-_ ](?:bukkit|spigot|paper)$/, '');
    }
  }
  if (!raw) return PLUGINS;
  if (raw.startsWith('/')) {
    const root = raw.split(' ')[0];
    const exact = index.filter(row => row.commands.some(c => c.split(' ')[0] === root));
    const found = exact.length ? exact : index.filter(row => row.commands.some(c => c.startsWith(raw)));
    return found.map(row => row.plugin);
  }
  const q = plain(raw);
  if (!q) return [];
  if (byId.has(q)) return [byId.get(q)];
  const terms = raw.split(' ').map(plain).filter(Boolean);
  function rank(row) {
    if (row.names.includes(q)) return 1;
    if (row.aliases.includes(q) || row.commands.some(c => plain(c.split(' ')[0]) === q)) return 2;
    if (row.names.some(name => name.startsWith(q))) return 3;
    if (row.aliases.some(name => name.startsWith(q))) return 4;
    if (row.words.some(word => word.includes(q))) return 5;
    if (terms.every(term => row.words.some(word => word.includes(term)))) return 6;
    return 0;
  }
  const ranked = index.map(row => ({ plugin: row.plugin, score: rank(row) }))
    .filter(hit => hit.score).sort((a, b) => a.score - b.score);
  const exact = ranked.some(hit => hit.score <= 2);
  return ranked.filter(hit => !exact || hit.score <= 2).map(hit => hit.plugin);
}

function toml(plugins) {
  return plugins.filter(p => !p.native).map(p => {
    const rules = BASE.concat(p.extra || []).map(permission => `"${permission}"`).join(', ');
    return `[plugins.overrides.${p.id}]\nallowed_permissions = [${rules}]`;
  }).join('\n\n');
}

function parseSaved(value) {
  try {
    const saved = JSON.parse(value);
    if (Array.isArray(saved)) return new Set(saved.filter(id => byId.has(id)));
  } catch { /* Ignore invalid browser data. */ }
  return new Set();
}

const formatSize = bytes => bytes >= 1e6
  ? `${(bytes / 1e6).toFixed(1)} MB` : `${Math.ceil(bytes / 1000)} KB`;
const releaseAge = now => (now - Date.parse(RELEASE.date + 'T00:00:00Z')) / 86400000;

function init() {
  const $ = id => document.getElementById(id);
  const motion = matchMedia('(prefers-reduced-motion: reduce)');
  const sheet = $('sheet');
  const input = $('q');
  const originalTitle = document.title;
  const textNodes = document.querySelectorAll('[data-i18n]');
  const labels = document.querySelectorAll('[data-label]');
  textNodes.forEach(node => { TEXT.en[node.dataset.i18n] ??= node.innerHTML; });
  labels.forEach(node => { TEXT.en[node.dataset.label] ??= node.getAttribute('aria-label'); });
  const t = key => TEXT[lang][key] ?? TEXT.en[key];

  let persistent = true;
  function read(key) {
    try { return localStorage.getItem(key); }
    catch { persistent = false; return null; }
  }
  function write(key, value) {
    try { localStorage.setItem(key, value); }
    catch { persistent = false; }
  }
  let lang = read('lang') === 'th' ? 'th' : 'en';
  const SAVED_KEY = 'pk-saved';
  let saved = parseSaved(read(SAVED_KEY));
  let category = 'all';
  let expanded = false;
  let matches = PLUGINS;
  let shown = null;
  let opener = null;
  let sequence = PLUGINS;
  let showHistory = false;
  let seen = read('seen-release') === VERSION;

  function el(tag, cls, text) {
    const node = document.createElement(tag);
    if (cls) node.className = cls;
    if (text != null) node.textContent = text;
    return node;
  }
  function icon(name) {
    const node = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    node.setAttribute('class', 'icon');
    node.setAttribute('aria-hidden', 'true');
    const use = document.createElementNS(node.namespaceURI, 'use');
    use.setAttribute('href', '#i-' + name);
    node.append(use);
    return node;
  }
  function button(cls, label) {
    const b = el('button', cls, label);
    b.type = 'button';
    return b;
  }
  function describe(btn, text) {
    btn.title = text;
    btn.setAttribute('aria-label', text);
  }
  function art(p, width) {
    const img = el('img');
    img.alt = '';
    img.width = img.height = width;
    img.loading = 'lazy';
    img.src = `img/${p.id}.webp`;
    return img;
  }
  function pluginLink(p, cls) {
    const link = el('a', cls);
    link.href = '#' + p.id;
    link.dataset.plugin = p.id;
    link.setAttribute('aria-haspopup', 'dialog');
    return link;
  }
  function press(btn, state) {
    btn.setAttribute('aria-pressed', String(state));
  }

  // The page remains visible without animation or an IntersectionObserver.
  const reveal = 'IntersectionObserver' in window ? new IntersectionObserver((entries, observer) => {
    for (const entry of entries) {
      if (!entry.isIntersecting) continue;
      if (!motion.matches) entry.target.classList.add('rise');
      observer.unobserve(entry.target);
    }
  }, { rootMargin: '0px 0px 48px' }) : null;
  document.querySelectorAll('.reveal').forEach(item => reveal?.observe(item));

  // Build each card and filter once. Repaint only what changed, preserving focus.
  const cards = new Map();
  const chips = new Map();
  function saveLabel(btn, p) {
    press(btn, saved.has(p.id));
    describe(btn, `${t(saved.has(p.id) ? 'remove' : 'save')} · ${p.name}`);
  }
  function toggleSaved(p) {
    if (saved.has(p.id)) saved.delete(p.id);
    else saved.add(p.id);
    write(SAVED_KEY, JSON.stringify([...saved]));
    paintSaved();
    if (category === 'saved') filterGrid();
    if (!persistent) notify(t('session_only'));
  }
  function paintSaved() {
    $('saved-count').textContent = saved.size;
    cards.forEach((card, id) => saveLabel(card.save, byId.get(id)));
    if (shown) saveLabel($('sheet-save'), shown);
  }
  addEventListener('storage', e => {
    if (e.key === SAVED_KEY || e.key === null) {
      saved = parseSaved(read(SAVED_KEY));
      paintSaved();
      if (category === 'saved') filterGrid();
    }
  });

  for (const [i, p] of PLUGINS.entries()) {
    const card = el('article', 'card');
    card.dataset.id = p.id;
    card.style.setProperty('--delay', (i % 3) * 45 + 'ms');
    const header = el('div', 'card-head');
    const name = el('h3');
    const link = pluginLink(p, 'card-link');
    link.textContent = p.name;
    name.append(link);
    const similar = el('p', 'similar');
    const title = el('div', 'card-title');
    title.append(name, similar);
    const save = button('icon-btn save');
    save.append(icon('save'));
    save.addEventListener('click', () => {
      const adjacent = card.nextElementSibling || card.previousElementSibling;
      toggleSaved(p);
      if (!card.isConnected) (adjacent?.querySelector('.save') || $('none-reset')).focus();
    });
    header.append(art(p, 56), title, save);
    const text = el('p', 'description');
    text.id = 'summary-' + p.id;
    link.setAttribute('aria-describedby', text.id);
    const foot = el('div', 'card-foot');
    const details = el('span', 'details');
    details.setAttribute('aria-hidden', 'true');
    const cmd = el('code', '', p.cmds[0].split(' ')[0]);
    foot.append(cmd);
    if (p.native) foot.append(el('span', 'badge native', 'Native'));
    foot.append(details);
    card.append(header, text, foot);
    cards.set(p.id, { card, similar, text, details, save });
    reveal?.observe(card);
  }

  for (const c of CATS) {
    const chip = button('chip');
    chip.dataset.category = c.id;
    chip.setAttribute('aria-controls', 'grid');
    chip.append(el('span'), el('span', 'tally'));
    chip.addEventListener('click', () => setCategory(c.id));
    chips.set(c.id, chip);
    $('chips').append(chip);
  }
  function setCategory(value) {
    category = value;
    filterGrid();
  }
  function paintCards() {
    for (const p of PLUGINS) {
      const { similar, text, details } = cards.get(p.id);
      similar.replaceChildren(t('rep') + ' ', el('b', '', p.rep));
      text.textContent = p[lang];
      details.replaceChildren(t('more'), icon('right'));
    }
    for (const c of CATS) chips.get(c.id).firstChild.textContent = c[lang];
    paintSaved();
    filterGrid();
  }

  function filterGrid() {
    const all = search(input.value);
    const inCategory = (p, id) => id === 'all' || p.cat === id;
    const isSaved = category === 'saved';
    for (const [id, chip] of chips) {
      press(chip, id === category);
      chip.lastChild.textContent = all.filter(p => inCategory(p, id)).length;
    }
    press($('saved-filter'), isSaved);
    const filtering = category !== 'all' || !!input.value.trim();
    matches = all.filter(p => isSaved ? saved.has(p.id) : inCategory(p, category));
    const canExpand = !filtering && matches.length > PREVIEW_COUNT;
    const visible = canExpand && !expanded ? matches.slice(0, PREVIEW_COUNT) : matches;
    const grid = $('grid');
    // Move only out-of-order cards. This also keeps a bookmark focused as it changes.
    const keep = new Set(visible.map(p => p.id));
    for (const card of [...grid.children]) if (!keep.has(card.dataset.id)) card.remove();
    visible.forEach((p, i) => {
      const node = cards.get(p.id).card;
      if (grid.children[i] !== node) grid.insertBefore(node, grid.children[i] || null);
    });
    $('clear-q').hidden = !input.value;
    $('samples').hidden = !matches.length || filtering;
    $('result-bar').hidden = !filtering;
    $('result-label').textContent = t('result')(matches.length, PLUGINS.length);
    $('shelf-count').textContent = t('result')(visible.length, PLUGINS.length);
    $('none').hidden = !!matches.length;
    const emptySaved = isSaved && !saved.size;
    $('empty-title').textContent = t(emptySaved ? 'no_saved' : 'no_match');
    $('empty-help').textContent = t(emptySaved ? 'no_saved_help' : 'no_match_help');
    $('more').parentElement.hidden = !canExpand;
    $('more').setAttribute('aria-expanded', String(expanded));
    $('more').firstChild.textContent = expanded ? t('show_less') : t('show_all')(matches.length);
    $('saved-info').hidden = !isSaved || !matches.length;
    if (isSaved) {
      const count = matches.filter(p => !p.native).length;
      $('saved-config').hidden = !count;
      $('saved-hint').textContent = t(persistent ? 'saved_here' : 'session_only') +
        (count ? ' ' + t('permissions_hint')(count) : '') +
        (count < matches.length ? ' ' + t('no_native_config') : '');
    }
  }
  function reset() {
    input.value = '';
    expanded = false;
    setCategory('all');
    input.focus({ preventScroll: true });
    $('plugins').scrollIntoView();
  }
  $('saved-filter').addEventListener('click', () => {
    if (category !== 'saved') input.value = '';
    setCategory(category === 'saved' ? 'all' : 'saved');
  });
  $('saved-config').addEventListener('click', () => copy(toml(matches), 'saved_copied'));
  $('reset').addEventListener('click', reset);
  $('none-reset').addEventListener('click', reset);
  $('clear-q').addEventListener('click', () => {
    input.value = '';
    input.focus();
    filterGrid();
  });
  $('samples').addEventListener('click', e => {
    const sample = e.target.closest('[data-sample]');
    if (!sample) return;
    input.value = sample.dataset.sample;
    filterGrid();
    input.focus({ preventScroll: true });
    input.select();
    $('plugins').scrollIntoView();
  });
  $('more').addEventListener('click', () => {
    expanded = !expanded;
    filterGrid();
    if (expanded) {
      const firstNew = $('grid').children[PREVIEW_COUNT];
      firstNew.querySelector('.card-link').focus({ preventScroll: true });
      firstNew.scrollIntoView({ block: 'nearest' });
    } else $('plugins').scrollIntoView();
  });
  input.addEventListener('input', filterGrid);
  input.addEventListener('keydown', e => {
    if (e.isComposing) return;
    if (e.key === 'Enter' && input.value.trim() && matches.length) {
      e.preventDefault();
      openSheet(matches[0], matches);
    }
  });

  // Copy feedback belongs to the active dialog, which sits above the rest of the page.
  let toastTimer;
  function notify(message) {
    const toast = sheet.open ? $('sheet-toast') : $('toast');
    clearTimeout(toastTimer);
    document.querySelectorAll('.toast.on').forEach(n => n.classList.remove('on'));
    toast.textContent = message;
    toast.classList.add('on');
    toastTimer = setTimeout(() => toast.classList.remove('on'), 2300);
  }
  async function copy(text, key) {
    if (!text) return;
    try {
      await navigator.clipboard.writeText(text);
      notify(t(key));
    } catch {
      const manual = $('manual');
      const pre = $('manual-text');
      pre.textContent = text;
      if (!manual.open) manual.showModal();
      pre.focus();
      const range = document.createRange();
      range.selectNodeContents(pre);
      const selection = getSelection();
      selection.removeAllRanges();
      selection.addRange(range);
    }
  }
  $('manual-close').addEventListener('click', () => $('manual').close());
  function onBackdrop(e) {
    if (e.target !== e.currentTarget) return false;
    const box = e.currentTarget.getBoundingClientRect();
    return e.clientX < box.left || e.clientX > box.right || e.clientY < box.top || e.clientY > box.bottom;
  }
  $('manual').addEventListener('click', e => { if (onBackdrop(e)) $('manual').close(); });

  // A dialog is one history entry. Stepping between plugins reuses that entry.
  // Back closes it and restores the exact section, query string and scroll position.
  function paintSheet() {
    const p = shown;
    $('sheet-pos').textContent = `${sequence.indexOf(p) + 1} / ${sequence.length}`;
    $('sheet-prev').disabled = $('sheet-next').disabled = sequence.length < 2;
    $('sheet-img').src = `img/${p.id}.webp`;
    $('sheet-cat').textContent = CATS.find(c => c.id === p.cat)[lang];
    $('sheet-kind').textContent = p.native ? 'Native' : 'WASM';
    $('sheet-kind').classList.toggle('native', !!p.native);
    $('sheet-name').textContent = p.name;
    $('sheet-rep').textContent = p.rep;
    $('sheet-text').textContent = p[lang];
    $('sheet-tip').textContent = p.tip[lang];
    saveLabel($('sheet-save'), p);
    const file = fileOf(p);
    $('sheet-file').textContent = `${file} · v${VERSION}`;
    $('sheet-dl').href = download(file);
    $('sheet-dl-size').textContent = formatSize(RELEASE.sizes[file]);
    $('sheet-path').textContent = `plugins/data/${p.id}/config.toml`;
    $('sheet-config').hidden = !!p.native;
    $('sheet-toml-code').textContent = toml([p]);
    $('sheet-rel').hidden = !p.rel?.length;
    $('sheet-rel-list').replaceChildren(...(p.rel || []).map(id => {
      const other = byId.get(id);
      const link = pluginLink(other, 'related');
      link.append(art(other, 22), other.name);
      return link;
    }));
    $('sheet-cmds').replaceChildren(...p.cmds.map(cmd => {
      const b = button('cmd');
      describe(b, `${t('copy_command')} ${cmd}`);
      b.append(el('code', '', cmd), icon('copy'));
      b.addEventListener('click', () => copy(cmd, 'commands_copied'));
      return b;
    }));
    document.title = `${p.name} · ${p.rep} | Pumpkin Plugins`;
  }
  function openSheet(p, list = PLUGINS, fromURL = false, source = document.activeElement) {
    const alreadyOpen = sheet.open;
    if (!alreadyOpen) opener = source;
    const relatedFocused = $('sheet-rel-list').contains(document.activeElement);
    sequence = list.includes(p) ? list : PLUGINS;
    shown = p;
    if (!fromURL) {
      const target = '#' + p.id;
      if (alreadyOpen) history.replaceState(history.state, '', target);
      else history.pushState({ pkSheet: true }, '', target);
    }
    $('sheet-toast').classList.remove('on');
    paintSheet();
    if (!alreadyOpen) sheet.showModal();
    else if (relatedFocused) $('sheet-close').focus({ preventScroll: true });
    sheet.querySelector('.sheet-grid').scrollTop = 0;
  }
  function hideSheet(restoreFocus = true) {
    shown = null;
    if (sheet.open) sheet.close();
    document.title = pageTitle();
    // Fragment navigation may focus the section after the native dialog closes.
    const target = opener?.isConnected ? opener : $('saved-filter');
    opener = null;
    if (restoreFocus && target !== document.body) requestAnimationFrame(() => {
      if (!sheet.open) target.focus({ preventScroll: true });
    });
  }
  function closeSheet() {
    if (history.state?.pkSheet) {
      history.back();
    } else {
      history.replaceState(null, '', location.pathname + location.search);
      hideSheet();
    }
  }
  function syncSheet() {
    const p = byId.get(location.hash.slice(1).toLowerCase());
    if (p && p !== shown) openSheet(p, sequence, true);
    else if (!p && shown) hideSheet();
  }
  function stepSheet(delta) {
    if (!shown || sequence.length < 2) return;
    const i = (sequence.indexOf(shown) + delta + sequence.length) % sequence.length;
    openSheet(sequence[i], sequence);
  }
  document.addEventListener('click', e => {
    const link = e.target.closest('a[data-plugin]');
    if (!link || e.defaultPrevented || e.button || e.ctrlKey || e.metaKey || e.altKey || e.shiftKey) return;
    e.preventDefault();
    const p = byId.get(link.dataset.plugin);
    openSheet(p, link.closest('#grid') ? matches : PLUGINS, false, link);
  });
  $('sheet-prev').addEventListener('click', () => stepSheet(-1));
  $('sheet-next').addEventListener('click', () => stepSheet(1));
  $('sheet-save').addEventListener('click', () => toggleSaved(shown));
  $('sheet-link').addEventListener('click', () => copy(location.origin + location.pathname + '#' + shown.id, 'link_copied'));
  $('sheet-toml').addEventListener('click', () => copy(toml([shown]), 'toml_copied'));
  $('sheet-close').addEventListener('click', closeSheet);
  $('sheet-install').addEventListener('click', e => {
    e.preventDefault();
    hideSheet(false);
    history.replaceState(null, '', '#install');
    $('install').scrollIntoView();
    $('methods').querySelector('[aria-pressed="true"]').focus({ preventScroll: true });
  });
  sheet.addEventListener('cancel', e => { e.preventDefault(); closeSheet(); });
  sheet.addEventListener('click', e => { if (onBackdrop(e)) closeSheet(); });
  addEventListener('popstate', syncSheet);
  addEventListener('hashchange', syncSheet);

  // Downloads come from the public release, independently of unreleased source changes.
  function date(iso) {
    return new Date(iso + 'T00:00:00Z').toLocaleDateString(lang === 'th' ? 'th-TH-u-ca-gregory' : 'en-US',
      { day: 'numeric', month: 'short', year: 'numeric', timeZone: 'UTC' });
  }
  function paintHistory() {
    const older = HISTORY.slice(1);
    const rows = showHistory ? older : older.slice(0, SHOWN_RELEASES);
    $('timeline').replaceChildren(...rows.map(r => {
      const item = el('li');
      const title = el('div', 'release-head');
      const version = el(r.tag ? 'a' : 'b', '', 'v' + r.v);
      if (r.tag) {
        version.href = GH + '/releases/tag/' + r.tag;
        version.target = '_blank';
        version.rel = 'noopener';
        version.append(icon('external'));
      }
      const when = el('time', '', date(r.d));
      when.dateTime = r.d;
      title.append(version, when);
      item.append(title, el('p', '', r[lang]));
      return item;
    }));
    $('more-rel').hidden = older.length <= SHOWN_RELEASES;
    $('more-rel').setAttribute('aria-expanded', String(showHistory));
    $('more-rel').firstChild.textContent = t(showHistory ? 'rel_less' : 'rel_more');
  }
  function paintReleases() {
    $('hero-zip').href = $('latest-zip').href = download(RELEASE.zip);
    $('hero-ver').textContent = $('latest-ver').textContent = RELEASE.tag;
    $('latest-zip-size').textContent = formatSize(RELEASE.sizes[RELEASE.zip]);
    $('latest-date').textContent = date(RELEASE.date);
    $('latest-date').dateTime = RELEASE.date;
    $('latest-text').textContent = $('news-what').textContent = HISTORY[0][lang];
    $('latest-gh').href = GH + '/releases/tag/' + RELEASE.tag;
    $('checksums').href = download('SHA256SUMS');
    $('news-ver').textContent = RELEASE.tag;
    const age = releaseAge(Date.now());
    $('news').hidden = seen || age < 0 || age >= 30;
    $('nav-dl').classList.toggle('unseen', !$('news').hidden);
    paintHistory();
  }
  function markSeen() {
    if (seen || $('news').hidden) return;
    seen = true;
    write('seen-release', VERSION);
    $('news').hidden = true;
    $('nav-dl').classList.remove('unseen');
  }
  for (const id of ['hero-zip', 'latest-zip', 'sheet-dl', 'news-close', 'nav-dl', 'latest-gh']) {
    $(id).addEventListener('click', markSeen);
  }
  $('news').querySelector('a').addEventListener('click', markSeen);
  $('more-rel').addEventListener('click', () => {
    showHistory = !showHistory;
    paintHistory();
    if (!showHistory) document.querySelector('.history').scrollIntoView({ block: 'nearest' });
  });

  $('methods').addEventListener('click', e => {
    const method = e.target.closest('[data-method]');
    if (!method) return;
    for (const b of $('methods').children) {
      press(b, b === method);
      $(b.dataset.method).hidden = b !== method;
    }
  });

  function observeVisibility(node, onChange) {
    let visible = !('IntersectionObserver' in window);
    const update = () => onChange(visible && !document.hidden);
    if (!visible) {
      new IntersectionObserver(([entry]) => {
        visible = entry.isIntersecting;
        update();
      }).observe(node);
    }
    document.addEventListener('visibilitychange', update);
    update();
  }

  // One scrollable row of real links. Touch, keyboard and wheel input take
  // precedence over automatic movement. Nothing is duplicated for the loop.
  const ticker = $('ticker');
  const tickerToggle = $('ticker-toggle');
  const shortcuts = PLUGINS.map(p => {
    const link = pluginLink(p, 'shortcut');
    link.append(art(p, 30), p.name);
    ticker.append(link);
    return link;
  });
  let tickerPaused = motion.matches;
  let tickTimer;
  let tickerVisible = false;
  function focusableShortcut() {
    const left = ticker.getBoundingClientRect().left;
    // Keep one tab stop and use arrow keys inside the row.
    const first = shortcuts.find(item => item.getBoundingClientRect().left >= left - 1);
    const active = ticker.contains(document.activeElement) ? document.activeElement : first;
    for (const item of shortcuts) item.tabIndex = item === active ? 0 : -1;
  }
  function scrollTicker(direction) {
    const x = ticker.scrollLeft;
    const max = ticker.scrollWidth - ticker.clientWidth;
    const positions = shortcuts.map(node => node.offsetLeft);
    let left;
    if (direction > 0) left = x >= max - 1 ? 0 : positions.find(pos => pos > x + 1);
    else left = x <= 1 ? max : positions.reverse().find(pos => pos < x - 1);
    ticker.scrollTo({ left, behavior: motion.matches || Math.abs(x - left) > ticker.clientWidth ? 'instant' : 'smooth' });
  }
  function updateTicker() {
    clearInterval(tickTimer);
    describe(tickerToggle, t(tickerPaused ? 'ticker_resume' : 'ticker_pause'));
    tickerToggle.replaceChildren(icon(tickerPaused ? 'play' : 'pause'));
    if (!tickerPaused && tickerVisible) {
      tickTimer = setInterval(() => {
        if (!ticker.matches(':hover, :focus-within') && !sheet.open) scrollTicker(1);
      }, 3600);
    }
  }
  function stopTicker() {
    if (tickerPaused) return;
    tickerPaused = true;
    updateTicker();
  }
  tickerToggle.addEventListener('click', () => {
    tickerPaused = !tickerPaused;
    updateTicker();
  });
  for (const [id, delta] of [['ticker-prev', -1], ['ticker-next', 1]]) {
    $(id).addEventListener('click', () => { stopTicker(); scrollTicker(delta); });
  }
  ticker.addEventListener('touchstart', stopTicker, { passive: true });
  ticker.addEventListener('wheel', e => { if (e.deltaX || e.shiftKey) stopTicker(); }, { passive: true });
  ticker.addEventListener('keydown', e => {
    const delta = { ArrowLeft: -1, ArrowRight: 1 }[e.key];
    if (!delta) return;
    e.preventDefault();
    stopTicker();
    const current = shortcuts.indexOf(e.target);
    shortcuts[(current + delta + shortcuts.length) % shortcuts.length].focus();
  });
  ticker.addEventListener('scroll', focusableShortcut, { passive: true });
  ticker.addEventListener('focusin', focusableShortcut);
  ticker.addEventListener('focusout', () => requestAnimationFrame(focusableShortcut));
  addEventListener('resize', focusableShortcut);
  observeVisibility(ticker, visible => { tickerVisible = visible; updateTicker(); });

  // Finite installation example, not an active connection to a server.
  const log = $('log');
  const logToggle = $('console-toggle');
  let logVisible = false;
  let logPaused = false;
  let loaded = motion.matches ? PLUGINS.length : 8;
  let logTimer;
  const logRows = PLUGINS.map(p => {
    const row = el('div', 'row');
    const link = pluginLink(p, 'log-link');
    link.textContent = p.id;
    row.append(el('span', 'ok', 'INFO'), ' Loaded ', link, el('span', 'version', ` (${VERSION})`));
    return row;
  });
  function focusableLog() {
    const active = log.querySelector('a:focus') || logRows[Math.ceil(log.scrollTop / logRows[0].offsetHeight)]?.querySelector('a');
    for (const link of log.querySelectorAll('a')) link.tabIndex = link === active ? 0 : -1;
  }
  function drawLog() {
    if (loaded < log.childElementCount) log.replaceChildren();
    for (let i = log.childElementCount; i < loaded; i++) log.append(logRows[i]);
    log.scrollTop = log.scrollHeight;
    focusableLog();
    $('console-stat').textContent = `${loaded}/${PLUGINS.length}`;
    logToggle.hidden = loaded === PLUGINS.length;
  }
  function updateConsole() {
    clearInterval(logTimer);
    describe(logToggle, t(logPaused ? 'console_resume' : 'console_pause'));
    logToggle.replaceChildren(icon(logPaused ? 'play' : 'pause'));
    if (logPaused || !logVisible || loaded === PLUGINS.length) return;
    logTimer = setInterval(() => {
      if (sheet.open || log.matches(':hover, :focus-within')) return;
      loaded += 1;
      drawLog();
      if (loaded >= PLUGINS.length) clearInterval(logTimer);
    }, 340);
  }
  function pauseLog() {
    if (loaded === PLUGINS.length || logPaused) return;
    logPaused = true;
    updateConsole();
  }
  log.addEventListener('wheel', pauseLog, { passive: true });
  log.addEventListener('touchstart', pauseLog, { passive: true });
  log.addEventListener('keydown', e => {
    if (e.key !== 'ArrowUp' && e.key !== 'ArrowDown') return;
    e.preventDefault();
    pauseLog();
    const row = e.target.closest('.row');
    const adjacent = e.key === 'ArrowUp' ? row?.previousElementSibling : row?.nextElementSibling;
    adjacent?.querySelector('a').focus();
  });
  log.addEventListener('scroll', focusableLog, { passive: true });
  log.addEventListener('focusin', focusableLog);
  log.addEventListener('focusout', () => requestAnimationFrame(focusableLog));
  logToggle.addEventListener('click', () => { logPaused = !logPaused; updateConsole(); });
  $('console-replay').addEventListener('click', () => {
    loaded = 1;
    logPaused = false;
    drawLog();
    updateConsole();
  });
  drawLog();
  observeVisibility(log, visible => { logVisible = visible; updateConsole(); });
  motion.addEventListener('change', () => {
    tickerPaused = motion.matches;
    updateTicker();
    if (motion.matches) {
      loaded = PLUGINS.length;
      drawLog();
      updateConsole();
    }
  });

  const menu = $('menu');
  const topbar = $('topbar');
  // Track the visible section without changing the URL or the back stack.
  const sections = [...$('navigation').children].map(link => ({ link, section: $(link.hash.slice(1)) }));
  let currentLink, navFrame;
  function updateSection() {
    navFrame = null;
    const edge = topbar.offsetHeight + Math.min(100, innerHeight / 6);
    const atEnd = scrollY + innerHeight >= document.documentElement.scrollHeight - 2;
    let active;
    for (const { link, section } of sections) {
      if (atEnd || section.getBoundingClientRect().top <= edge) active = link;
    }
    if (active === currentLink) return;
    currentLink?.removeAttribute('aria-current');
    currentLink = active;
    active?.setAttribute('aria-current', 'location');
  }
  function queueSection() {
    navFrame ??= requestAnimationFrame(updateSection);
  }
  addEventListener('scroll', queueSection, { passive: true });
  addEventListener('resize', queueSection);
  if ('ResizeObserver' in window) new ResizeObserver(queueSection).observe(document.querySelector('main'));
  queueSection();

  function setMenu(open) {
    menu.setAttribute('aria-expanded', String(open));
    topbar.classList.toggle('open', open);
  }
  menu.addEventListener('click', () => {
    const open = menu.getAttribute('aria-expanded') !== 'true';
    setMenu(open);
    if (open) $('navigation').firstElementChild.focus({ preventScroll: true });
  });
  document.addEventListener('click', e => {
    if (!topbar.contains(e.target) || e.target.closest('a')) setMenu(false);
  });
  document.addEventListener('focusin', e => { if (!topbar.contains(e.target)) setMenu(false); });
  matchMedia('(max-width: 820px)').addEventListener('change', () => setMenu(false));
  document.addEventListener('keydown', e => {
    if (e.defaultPrevented || e.altKey || e.ctrlKey || e.metaKey || e.isComposing || $('manual').open) return;
    if (sheet.open) {
      if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
        e.preventDefault();
        stepSheet(e.key === 'ArrowLeft' ? -1 : 1);
      }
    } else if (e.key === 'Escape' && topbar.classList.contains('open')) {
      setMenu(false);
      menu.focus();
    } else if (e.key === '/' && e.target !== input) {
      e.preventDefault();
      setMenu(false);
      $('plugins').scrollIntoView();
      input.focus({ preventScroll: true });
      input.select();
    }
  });

  function pageTitle() {
    return lang === 'en' ? originalTitle : `Pumpkin Plugins | ${PLUGINS.length} ปลั๊กอิน Rust สำหรับ PumpkinMC`;
  }
  function paintLanguage() {
    document.documentElement.lang = lang;
    document.title = pageTitle();
    // Translations are bundled markup, never derived from search or storage.
    textNodes.forEach(node => { node.innerHTML = t(node.dataset.i18n); });
    labels.forEach(node => {
      const text = t(node.dataset.label);
      if (node.matches('button, a')) node.title = text;
      node.setAttribute('aria-label', text);
    });
    for (const b of $('lang').children) press(b, b.dataset.lang === lang);
    input.placeholder = t('placeholder');
    $('install-doc').href = GH + (lang === 'th' ? '/blob/main/docs/README.th.md#ติดตั้ง' : '#install');
    paintCards();
    paintReleases();
    updateTicker();
    updateConsole();
    if (shown) paintSheet();
  }
  $('lang').addEventListener('click', e => {
    const button = e.target.closest('[data-lang]');
    if (!button || button.dataset.lang === lang) return;
    lang = button.dataset.lang;
    write('lang', lang);
    paintLanguage();
  });

  $('mcsv').hidden = true;
  paintLanguage();
  document.documentElement.classList.add('ready');
  focusableShortcut();
  focusableLog();
  syncSheet();
  if (!$('news').hidden && 'IntersectionObserver' in window) {
    const watch = new IntersectionObserver(([entry]) => {
      if (!entry.isIntersecting) return;
      markSeen();
      watch.disconnect();
    }, { threshold: 0.25 });
    watch.observe(document.querySelector('.latest'));
  }
  const count = $('count');
  count.textContent = PLUGINS.length;
  if (!motion.matches && !location.hash) {
    const start = performance.now();
    function tick(now) {
      const k = motion.matches ? 1 : Math.min(1, (now - start) / 650);
      count.textContent = Math.round(PLUGINS.length * (1 - (1 - k) ** 3));
      if (k < 1) requestAnimationFrame(tick);
    }
    requestAnimationFrame(tick);
  }
}

init();
