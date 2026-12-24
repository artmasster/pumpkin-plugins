'use strict';
// pk-plugin.mcsv.me. No libraries, no network calls: everything the page shows is in this file.

// The release the download buttons point at: files attached to the GitHub release of this tag.
// `sizes` are the attached files' byte counts (written when the release is made).
const RELEASE = {
  version: '0.10.1', tag: 'v0.10.1', date: '2026-11-20', zip: 'pumpkin-plugins-0.10.1.zip',
  sizes: {
    'basics.wasm': 1733931, 'blocklog.wasm': 1368742, 'chatguard.wasm': 992926, 'claims.wasm': 1136193,
    'clans.wasm': 1030800, 'cleaner.wasm': 994349, 'cosmetics.wasm': 1130101, 'crates.wasm': 1082920,
    'crops.wasm': 1131666, 'customitems.wasm': 1268072, 'discordlink.wasm': 1085929, 'furniture.wasm': 1079368,
    'graves.wasm': 1035857, 'imagemap.wasm': 1285251, 'jobs.wasm': 1107386, 'libpregen.so': 42314784,
    'login.wasm': 1094541, 'market.wasm': 1065552, 'mobs.wasm': 1152949, 'models.wasm': 1501673,
    'monitor.wasm': 1020760, 'motd.wasm': 966730, 'npcs.wasm': 1170722, 'perms.wasm': 1597487,
    'pets.wasm': 1099964, 'placeholders.wasm': 981076, 'pumpkin-plugins-0.10.1.zip': 21760666, 'quests.wasm': 1139316,
    'regions.wasm': 1039793, 'resourcepack.wasm': 1079511, 'rewards.wasm': 1020001, 'scripts.wasm': 1863753,
    'skills.wasm': 1093996, 'skins.wasm': 1112241, 'tablist.wasm': 1002681, 'veinminer.wasm': 978514,
    'worldmap.wasm': 1299223, 'worldtools.wasm': 1201450,
  },
};
const VERSION = RELEASE.version;
const GH = 'https://github.com/artmasster/pumpkin-plugins';
const download = (file) => `${GH}/releases/download/${RELEASE.tag}/${file}`;
const fileOf = (p) => (p.native ? 'libpregen.so' : `${p.id}.wasm`);

// Every release, newest first. Downloads exist for the newest one only (the GitHub repository
// starts at 0.7.1); older releases ran earlier, and names before 0.6.0 were different.
const HISTORY = [
  { v: '0.10.1', d: '2026-11-20', th: 'เพิ่ม 16 ตัว ตั้งแต่ NPC อาชีพ เควสต์ แคลน ตลาด ไปจนถึงกล่องสุ่ม สัตว์เลี้ยง หลุมศพ ของแต่งตัว และปลูกผัก รวมเป็น 37 ตัว', en: 'Sixteen new plugins, from NPCs, jobs, quests, clans and a market to crates, pets, graves, cosmetics and crops. Thirty-seven plugins.' },
  { v: '0.10.0', d: '2026-11-19', th: 'ชุด 16 ตัวใหม่ขึ้นเซิร์ฟของ MCSV ก่อน · 0.10.1 ทำให้ทุกตัวบอกสถานะว่ากำลังทำงาน และ Clans ตอบใน console ตอนยังไม่มีแคลน', en: 'The sixteen new plugins on MCSV servers first. 0.10.1 makes every plugin report that it is running, and Clans answers in the console when there are no clans yet.' },
  { v: '0.9.0', d: '2026-11-16', th: 'เพิ่ม Models (โมเดลเคลื่อนไหวจากไฟล์ Blockbench) และ Mobs (mob กำหนดเอง มี skill ของดรอป และจุดเกิด) รวมเป็น 21 ตัว', en: 'Adds Models (animated models from Blockbench files) and Mobs (custom mobs with skills, drops and spawners). Twenty-one plugins.' },
  { v: '0.8.0', d: '2026-11-16', th: 'เพิ่ม CustomItems: ไอเท็มหน้าตาของเซิร์ฟเอง สร้างและส่ง resource pack ให้ มีหน้าต่างคราฟ รวมเป็น 19 ตัว', en: 'Adds CustomItems: items with their own look, a resource pack built and sent by the plugin, and a crafting window. Nineteen plugins.' },
  { v: '0.7.1', d: '2026-11-14', th: 'รุ่นแรกที่เปิดให้ดาวน์โหลดบน GitHub · หน้าเว็บแก้สิทธิ์ของ Perms ปิดไว้จนกว่าจะตั้ง editor-url เอง', en: 'First release with downloads on GitHub. The Perms web editor stays off until you set editor-url.' },
  { v: '0.7.0', d: '2026-11-14', th: 'เพิ่ม ResourcePack, Skins, Placeholders และ ImageMap รวมเป็น 18 ตัว', en: 'Adds ResourcePack, Skins, Placeholders and ImageMap: eighteen plugins.' },
  { v: '0.6.2', d: '2026-11-14', th: 'Perms มีหน้าเว็บแก้สิทธิ์ /lp editor แบบ LuckPerms', en: 'Perms gets a LuckPerms-style web editor, /lp editor.' },
  { v: '0.6.1', d: '2026-11-14', th: 'WorldMap เปิดเว็บแผนที่สดได้เองจากพอร์ตของเซิร์ฟ', en: 'WorldMap serves a live web map from a server port.' },
  { v: '0.6.0', d: '2026-11-13', th: 'เปลี่ยนชื่อทุกตัวเป็นชื่อที่อ่านแล้วรู้ว่าทำอะไร (เช่น Nexus เป็น Basics) ข้อมูลเดิมย้ายตามให้เอง', en: 'Every plugin gets a plain name (Nexus became Basics); existing data moves over by itself.' },
  { v: '0.5.2', d: '2026-11-13', th: 'WorldTools และ Perms รอบสอง · Claims กันธนูยิงในที่ดิน', en: 'Second round for WorldTools and Perms; Claims stops arrows on claimed land.' },
  { v: '0.5.1', d: '2026-11-12', th: 'เพิ่ม WorldMap · Basics มีร้านค้า เมนูหีบ และป้ายลอย', en: 'Adds WorldMap; Basics gets a shop, chest menus and holograms.' },
  { v: '0.5.0', d: '2026-11-12', th: 'เพิ่มเก้าตัว: Perms, Login, Claims, BlockLog, Scripts, DiscordLink, Monitor, Cleaner, Motd · ปลั๊กอินคุยกันเองได้', en: 'Nine new plugins: Perms, Login, Claims, BlockLog, Scripts, DiscordLink, Monitor, Cleaner, Motd. Plugins can talk to each other.' },
  { v: '0.4.1', d: '2026-11-11', th: 'WorldTools งานใหญ่ไม่ทำให้เซิร์ฟกระตุก', en: 'Big WorldTools jobs no longer stall the server.' },
  { v: '0.4.0', d: '2026-11-11', th: 'เพิ่ม TabList และ WorldTools · Basics มีคำสั่งชุดที่สาม', en: 'Adds TabList and WorldTools; a third set of Basics commands.' },
  { v: '0.3.0', d: '2026-11-11', th: 'Basics: jail, freeze, warn, tempban, vanish, ขายของ · Pregen พักเองเมื่อเซิร์ฟช้า', en: 'Basics: jail, freeze, warn, tempban, vanish, selling. Pregen pauses when the server is slow.' },
  { v: '0.2.2', d: '2026-11-11', th: 'แก้เซิร์ฟดับเมื่อพิมพ์คำสั่งที่มี argument ใน console · Pregen ทำงานต่อหลังรีสตาร์ต', en: 'Fixes a server stop when typing commands with arguments in the console; Pregen resumes after a restart.' },
  { v: '0.2.0', d: '2026-11-10', th: 'Basics: ยศ แชต mute kit จดหมาย AFK และสุ่มเทเลพอร์ต', en: 'Basics: ranks, chat, mute, kits, mail, AFK and random teleport.' },
  { v: '0.1.0', d: '2026-11-10', th: 'รุ่นแรก: Pregen และ Basics', en: 'First release: Pregen and Basics.' },
];
const SHOWN_RELEASES = 5;

const BASE = ['fs.read.data', 'fs.write.data'];
const NET = ['http.outbound', 'network.dns'];

// id, name, what it stands in for (and other names people type), category, text, commands, extra sandbox permissions, related plugin ids
const PLUGINS = [
  { id: 'basics', name: 'Basics', rep: 'CMI / EssentialsX', aka: 'essentials essx cmi homes warp tpa economy kit', cat: 'core', rel: ['perms', 'placeholders', 'discordlink'],
    th: 'คำสั่งพื้นฐานครบชุด: บ้าน warp tpa สุ่มเทเลพอร์ต ยศ แชต kit เงิน และเครื่องมือดูแลผู้เล่น',
    en: 'The everyday commands: homes, warps, tpa, random teleport, ranks, chat, kits, economy and moderation.',
    cmds: ['/home', '/warp', '/spawn', '/tpa', '/rtp', '/kit', '/rank', '/balance', '/pay', '/basics'] },
  { id: 'perms', name: 'Perms', rep: 'LuckPerms', aka: 'lp permissions permissionsex groupmanager rank', cat: 'core', extra: NET, rel: ['basics', 'tablist', 'placeholders'],
    th: 'ระบบสิทธิ์เต็มรูปแบบ ใช้ /lp แบบเดียวกับ LuckPerms: กลุ่ม สืบทอด ลำดับยศ prefix และสิทธิ์ชั่วคราว',
    en: 'Full permissions with the /lp syntax: groups, inheritance, tracks, prefixes and temporary nodes.',
    cmds: ['/lp user <name> permission set <node>', '/lp group <group> parent add <group>', '/lp creategroup <name>', '/lp listgroups', '/lp editor'] },
  { id: 'login', name: 'Login', rep: 'AuthMe', aka: 'authme register password nlogin offline cracked', cat: 'core', rel: ['basics', 'skins'],
    th: 'สมัครและล็อกอินด้วยรหัสผ่าน สำหรับเซิร์ฟ offline mode กันคนอื่นสวมชื่อ',
    en: 'Register and log in with a password on offline-mode servers, so nobody can take your name.',
    cmds: ['/register', '/login', '/changepassword', '/logout', '/auth'] },
  { id: 'placeholders', name: 'Placeholders', rep: 'PlaceholderAPI', aka: 'papi placeholder variables', cat: 'core', rel: ['basics', 'perms', 'tablist'],
    th: 'ตัวแปรแบบ %player_name% ที่ปลั๊กอินตัวอื่นหยิบไปใช้ได้ เช่น ยอดเงินและ prefix',
    en: '%player_name% style placeholders the other plugins can use, such as balances and prefixes.',
    cmds: ['/papi parse me %player_name%', '/papi list', '/papi reload'] },
  { id: 'claims', name: 'Claims', rep: 'GriefPrevention', aka: 'grief protection land claim towny residence worldguard', cat: 'guard', rel: ['furniture', 'blocklog'],
    th: 'จองที่ดินด้วยพลั่วทอง คนอื่นขุด วาง หรือเปิดหีบในที่ของคุณไม่ได้',
    en: 'Claim land with a golden shovel; nobody else can break, build or open chests there.',
    cmds: ['/claim', '/trust', '/untrust', '/trustlist', '/claimslist', '/abandonclaim'] },
  { id: 'blocklog', name: 'BlockLog', rep: 'CoreProtect', aka: 'co coreprotect rollback logblock prism grief log', cat: 'guard', rel: ['worldtools', 'basics'],
    th: 'บันทึกว่าใครทำอะไร ที่ไหน เมื่อไร ตรวจด้วยการคลิก แล้วย้อนกลับได้',
    en: 'Records who did what, where and when. Inspect by clicking, then roll it back.',
    cmds: ['/co inspect', '/co lookup', '/co rollback u:name t:1h r:20', '/co restore', '/co undo'] },
  { id: 'regions', name: 'Regions', rep: 'WorldGuard', aka: 'worldguard wg region regions flags protect spawn pvp', cat: 'guard', rel: ['claims'],
    th: 'พื้นที่ป้องกันของแอดมินพร้อม flag เช่น ห้ามสร้าง pvp การเกิดของ mob ระเบิด ไฟลาม และข้อความต้อนรับ',
    en: 'Admin regions with flags such as build, pvp, mob spawning, explosions, fire spread and greeting messages.',
    cmds: ['/rg pos1', '/rg pos2', '/rg define <name>', '/rg flag <region> <flag> <value>', '/rg addmember <region> <player>', '/rg list'] },
  { id: 'chatguard', name: 'ChatGuard', rep: 'ChatControl', aka: 'chatcontrol chat filter swear censor spam antispam advertising', cat: 'guard', rel: ['basics'],
    th: 'กรองคำหยาบไทยและอังกฤษแม้เขียนเลี่ยง กันโฆษณา IP และโดเมน กันพิมพ์เร็ว พิมพ์ซ้ำ และตะโกน',
    en: 'Filters Thai and English swearing even when disguised, and stops IP and domain ads, spam, repeats and shouting.',
    cmds: ['/chatguard test <text>', '/chatguard reload'] },
  { id: 'worldtools', name: 'WorldTools', rep: 'WorldEdit', aka: 'we fawe fastasyncworldedit schematic build', cat: 'world', rel: ['blocklog'],
    th: 'แก้โลกทีละมาก ๆ: เลือกพื้นที่ เติม แทนที่ คัดลอก วาง และย้อนกลับ',
    en: 'Edit the world in bulk: select, set, replace, copy, paste and undo.',
    cmds: ['//wand', '//set', '//replace', '//copy', '//paste', '//undo', '//schem'] },
  { id: 'worldmap', name: 'WorldMap', rep: 'BlueMap / squaremap', aka: 'dynmap bluemap squaremap pl3xmap map web', cat: 'world', extra: ['network.tcp.bind'], rel: ['pregen'],
    th: 'แผนที่โลก 2 มิติที่วาดเองตามที่ผู้เล่นเดินผ่าน เปิดดูสด ๆ ผ่านเว็บได้',
    en: 'A top-down map drawn as players explore, with a live web view.',
    cmds: ['/worldmap render', '/worldmap web <port>', '/worldmap export', '/worldmap status'] },
  { id: 'pregen', name: 'Pregen', rep: 'Chunky', aka: 'chunky pregenerate worldborder chunk generator', cat: 'world', native: true, rel: ['worldmap'],
    th: 'สร้างโลกล่วงหน้าให้เดินไปพื้นที่ใหม่แล้วไม่แล็ก หยุดแล้วทำต่อได้แม้ปิดเซิร์ฟ',
    en: 'Pre-generates the world so new areas do not lag. Pause and resume, even across restarts.',
    cmds: ['/pregen start', '/pregen pause', '/pregen continue', '/pregen radius', '/chunky'] },
  { id: 'imagemap', name: 'ImageMap', rep: 'ImageOnMap', aka: 'imageonmap image map poster picture', cat: 'world', extra: NET,
    th: 'เปลี่ยนรูปจากลิงก์เป็นแผนที่ติดผนัง ทำโปสเตอร์หลายแผ่นได้',
    en: 'Turns an image link into wall maps and posters made of several maps.',
    cmds: ['/tomap <link> 2x2', '/imagemap list', '/imagemap get <name>'] },
  { id: 'tablist', name: 'TabList', rep: 'TAB', aka: 'tab nametag scoreboard sidebar header footer', cat: 'look', rel: ['perms', 'placeholders'],
    th: 'หน้ารายชื่อผู้เล่น: หัวและท้ายแบบเคลื่อนไหว prefix ตามกลุ่ม และกระดานข้างจอ',
    en: 'The player list: animated header and footer, group prefixes and a sidebar.',
    cmds: ['/tablist reload'] },
  { id: 'motd', name: 'Motd', rep: 'MiniMOTD / Maintenance', aka: 'minimotd maintenance serverlistplus motd', cat: 'look',
    th: 'ข้อความหน้ารายการเซิร์ฟสลับได้หลายแบบ และโหมดปิดปรับปรุง',
    en: 'Rotating server list messages and a maintenance mode.',
    cmds: ['/maintenance on 30m', '/maintenance off', '/maintenance add <player>', '/maintenance status'] },
  { id: 'skins', name: 'Skins', rep: 'SkinsRestorer', aka: 'skinsrestorer skin offline', cat: 'look', extra: NET, rel: ['login'],
    th: 'ให้ผู้เล่นมี skin บนเซิร์ฟ offline mode จากชื่อบัญชีหรือลิงก์รูป',
    en: 'Skins on offline-mode servers, from an account name or an image link.',
    cmds: ['/skin <account>', '/skin url <link>', '/skin clear', '/skin update'] },
  { id: 'resourcepack', name: 'ResourcePack', rep: 'Resource Pack Downloader / ForcePack', aka: 'forcepack resource pack texture rp', cat: 'look', extra: NET,
    th: 'ส่ง resource pack ให้ผู้เล่นตอนเข้าเกม มีหลาย pack แยกตามโลก และบังคับได้',
    en: 'Sends resource packs on join: several packs, per world, with optional enforcement.',
    cmds: ['/rp', '/rp list', '/rp send <player>', '/rp hash'] },
  { id: 'customitems', name: 'CustomItems', rep: 'Oraxen / ItemsAdder / Nexo', aka: 'oraxen itemsadder nexo custom items model texture glyph', cat: 'look', extra: ['network.tcp.bind'], rel: ['cosmetics', 'crops', 'furniture'],
    th: 'ไอเท็มหน้าตาของเซิร์ฟเอง: เขียนไม่กี่บรรทัดแล้ววางรูป ปลั๊กอินสร้างและส่ง resource pack ให้ มีหน้าต่างคราฟ',
    en: 'Items with their own look from a few lines and a picture: builds and sends the resource pack itself, with a crafting window.',
    cmds: ['/craft', '/customitems', '/customitems give <player> <id>', '/customitems reload', '/customitems pack'] },
  { id: 'models', name: 'Models', rep: 'ModelEngine', aka: 'modelengine model engine meg bettermodel blockbench bbmodel animated', cat: 'look', extra: ['network.tcp.bind'], rel: ['cosmetics', 'mobs', 'npcs', 'pets', 'crops'],
    th: 'โมเดลเคลื่อนไหวจากไฟล์ Blockbench: วางในโลก ใส่ให้ mob หรือสวมเอง ปลั๊กอินสร้างและส่ง resource pack ให้',
    en: 'Animated models from Blockbench files: standing in the world, on a creature or worn, with the resource pack built and sent by the plugin.',
    cmds: ['/models place <model>', '/models attach <model>', '/models wear <model>', '/models play . <animation>', '/models list'] },
  { id: 'cosmetics', name: 'Cosmetics', rep: 'HMCCosmetics', aka: 'hmccosmetics cosmetic cosmetics hat hats wardrobe backpack balloon', cat: 'look', rel: ['models', 'customitems'],
    th: 'ตู้เสื้อผ้าให้ผู้เล่นใส่หมวก ของติดหลัง และของลอยตามตัว จากโมเดลของ Models หรือไอเท็มของ CustomItems ต้องมี Models',
    en: 'A wardrobe of hats, back items and floating things, made from Models models or CustomItems items. Needs Models.',
    cmds: ['/cosmetics', '/cosmetics wear <id>', '/cosmetics remove all', '/cosmetics list'] },
  { id: 'furniture', name: 'Furniture', rep: 'ItemsAdder / Nexo furniture', aka: 'furniture itemsadder nexo oraxen chair table sit decoration', cat: 'look', rel: ['claims', 'customitems', 'models'],
    th: 'เฟอร์นิเจอร์วางจากไอเท็ม หันตามผู้เล่น นั่งได้ ทึบได้ ตีเพื่อเก็บคืน และเคารพที่ดินของ Claims',
    en: 'Furniture placed from an item: faces the player, can be sat on or solid, comes back when hit, and respects Claims.',
    cmds: ['/furniture give <player> <id>', '/furniture list', '/furniture info <id>', '/furniture reload'] },
  { id: 'npcs', name: 'Npcs', rep: 'Citizens', aka: 'citizens npc npcs znpcs fancynpcs villager dialog shopkeeper', cat: 'world', rel: ['models', 'quests'],
    th: 'NPC ที่คลิกแล้วพูด สั่งคำสั่ง วาร์ป หรือเสนอเควสต์ หันหาผู้เล่น เดินตามจุด และใส่โมเดลของ Models ได้',
    en: 'NPCs that talk, run commands, teleport or offer quests when clicked. They face players, walk paths and can wear a Models model.',
    cmds: ['/npc create <name>', '/npc select <id>', '/npc type <creature>', '/npc model <model>', '/npc action', '/npc path', '/npc list'] },
  { id: 'mobs', name: 'Mobs', rep: 'MythicMobs', aka: 'mythicmobs mythic mobs boss custom mob spawner elitemobs', cat: 'world', rel: ['models', 'customitems'],
    th: 'mob กำหนดเองจากไฟล์ตั้งค่า: ค่าพลัง พฤติกรรม skill ของดรอป boss bar และจุดเกิด ใส่โมเดลของ Models ได้',
    en: 'Custom mobs from config: stats, behaviour, skills, drops, boss bars and spawners. They wear a model when Models is installed.',
    cmds: ['/mobs spawn <mob>', '/mobs spawner add <name> <mob>', '/mobs list', '/mobs near', '/mobs reload'] },
  { id: 'jobs', name: 'Jobs', rep: 'Jobs Reborn', aka: 'jobs jobsreborn job work money income', cat: 'play', rel: ['basics'],
    th: 'อาชีพที่ได้เงินและ xp จากการขุด วาง ฆ่า ตกปลา คราฟต์ เผา กิน และทำให้สัตว์เชื่อง เลเวลสูงได้มากขึ้น',
    en: 'Jobs that pay money and xp for breaking, placing, killing, fishing, crafting, smelting, eating and taming, with more pay per level.',
    cmds: ['/jobs', '/jobs join <job>', '/jobs leave <job>', '/jobs stats', '/jobs top'] },
  { id: 'quests', name: 'Quests', rep: 'Quests / BetonQuest', aka: 'quests betonquest quest mission task daily', cat: 'play', rel: ['npcs', 'basics'],
    th: 'เควสต์จากการกระทำ คุยกับ NPC หรือนำของมาส่ง รางวัลเป็นของ เงิน หรือคำสั่ง รับจากหน้าต่างหรือจาก NPC',
    en: 'Quests built from actions, talking to an NPC or bringing items, with item, money or command rewards. Taken from a window or an NPC.',
    cmds: ['/quests', '/quests accept <quest>', '/quests abandon <quest>', '/quests list'] },
  { id: 'skills', name: 'Skills', rep: 'mcMMO / AuraSkills', aka: 'mcmmo auraskills skill skills level rpg', cat: 'play',
    th: 'ทักษะที่เลเวลขึ้นจากการกระทำ ได้ดรอปสองเท่าและดาเมจเพิ่มตามเลเวล พร้อมอันดับ',
    en: 'Skills that level up from what you do, with double drops, extra damage per level and a leaderboard.',
    cmds: ['/skills', '/skills stats', '/skills top'] },
  { id: 'clans', name: 'Clans', rep: 'SimpleClans', aka: 'simpleclans clan clans guild party team factions', cat: 'play',
    th: 'แคลนมีแท็กและยศ เชิญด้วยปุ่มในแชต แชตแคลน บ้านแคลน และกันตีพวกเดียวกัน',
    en: 'Clans with tags and ranks, invites by a chat button, clan chat, a clan home and no friendly fire.',
    cmds: ['/clan create <tag> <name>', '/clan invite <player>', '/clan home', '/cc <message>', '/clan list'] },
  { id: 'market', name: 'Market', rep: 'AuctionHouse', aka: 'auctionhouse auction ah market trade playershop sell', cat: 'play', rel: ['basics'],
    th: 'ตลาดให้ผู้เล่นลงขายของในมือ ซื้อผ่านหน้าต่างยืนยัน คนขายได้เงินหักภาษี ของหมดเวลาคืนเข้ากล่อง',
    en: 'A player market: sell what you hold, buy through a confirm window, sellers are paid minus tax and expired items come back.',
    cmds: ['/market', '/market sell <price>', '/market mine', '/market box', '/ah'] },
  { id: 'crates', name: 'Crates', rep: 'CrazyCrates', aka: 'crazycrates excellentcrates crate crates key lootbox gacha', cat: 'play',
    th: 'กล่องสุ่มรางวัลเปิดด้วยกุญแจ หน้าต่างหมุนแล้วหยุดที่รางวัลตามน้ำหนัก ดูรางวัลพร้อมโอกาสได้',
    en: 'Crates opened with keys: a window that spins and stops on a weighted prize, and a preview with the odds.',
    cmds: ['/crates set <crate>', '/crates key <player> <crate> <amount>', '/crates preview <crate>', '/crates list', '/crates reload'] },
  { id: 'rewards', name: 'Rewards', rep: 'DailyRewards / PlaytimeRewards', aka: 'dailyrewards playtimerewards daily reward rewards playtime streak login', cat: 'play', rel: ['basics'],
    th: 'รางวัลรายวันต่อเนื่อง (ขาดวันเริ่มใหม่) และรางวัลตามเวลาเล่น เตือนตอนเข้าเกมพร้อมปุ่มรับ',
    en: 'Daily rewards with a streak (miss a day and it starts over) and playtime rewards, with a reminder and a claim button on join.',
    cmds: ['/daily', '/daily claim', '/daily playtime'] },
  { id: 'pets', name: 'Pets', rep: 'MyPet', aka: 'mypet pet pets companion mount ride', cat: 'play', rel: ['models'],
    th: 'สัตว์เลี้ยงเดินตามตัว ตีไม่ตาย ตั้งชื่อได้ ขี่ได้ และใส่โมเดลของ Models ได้',
    en: 'Pets that follow you, cannot be hurt, take a name, can be ridden and can wear a Models model.',
    cmds: ['/pets', '/pets call <pet>', '/pets dismiss', '/pets name <name>'] },
  { id: 'graves', name: 'Graves', rep: 'GravesX', aka: 'gravesx graves grave death deathchest corpse', cat: 'play',
    th: 'ตายแล้วของเข้าหลุมศพที่จุดตาย เจ้าของได้คืนครบตำแหน่งเดิม คนอื่นเปิดได้หลังเวลาที่ตั้ง',
    en: 'Your items go into a grave where you die. Open it to get them back in the same slots; others can open it after a set time.',
    cmds: ['/graves', '/graves list all', '/graves tp <id>', '/graves remove <id>'] },
  { id: 'veinminer', name: 'VeinMiner', rep: 'VeinMiner / TreeCapitator', aka: 'veinminer treecapitator timber treefeller vein ore mining', cat: 'play',
    th: 'ย่อแล้วขุดแร่หรือตัดไม้ได้ทั้งสายในครั้งเดียว ของเข้ากระเป๋า เครื่องมือสึกตามจริง',
    en: 'Crouch to mine a whole vein or fell a whole tree at once. Drops go into your inventory and the tool wears as usual.',
    cmds: ['/veinminer'] },
  { id: 'crops', name: 'Crops', rep: 'CustomCrops', aka: 'customcrops crop crops farming farm plants garden seeds', cat: 'play', rel: ['customitems', 'models'],
    th: 'ผักกำหนดเอง ปลูกจากเมล็ด โตตามเวลา เก็บแล้วปลูกซ้ำได้ ใช้ไอเท็มของ CustomItems และโมเดลของ Models ได้',
    en: 'Custom crops: plant a seed, it grows over time, harvest and replant. Works with CustomItems items and Models models.',
    cmds: ['/crops list', '/crops info', '/crops near', '/crops reload'] },
  { id: 'monitor', name: 'Monitor', rep: 'spark', aka: 'spark tps lag profiler timings', cat: 'ops',
    th: 'ดูสุขภาพเซิร์ฟ: TPS เวลาต่อ tick ping และจำนวน entity',
    en: 'Server health: TPS, time per tick, ping and entity counts.',
    cmds: ['/tps', '/spark health', '/spark entities', '/spark ping'] },
  { id: 'cleaner', name: 'Cleaner', rep: 'ClearLag', aka: 'clearlag clearlagg lagg items mob limit', cat: 'ops',
    th: 'ล้างของตกพื้นตามรอบเวลา เตือนก่อนล้าง และจำกัด mob ต่อ chunk',
    en: 'Clears dropped items on a schedule with a warning, and limits mobs per chunk.',
    cmds: ['/cleaner now', '/cleaner check', '/cleaner next', '/lagg'] },
  { id: 'discordlink', name: 'DiscordLink', rep: 'DiscordSRV', aka: 'discordsrv discord chat webhook bridge', cat: 'ops', extra: NET, rel: ['basics'],
    th: 'เชื่อมแชตในเกมกับห้อง Discord สองทาง ผ่าน webhook หรือบอท',
    en: 'Game chat to a Discord channel and back, through a webhook or a bot.',
    cmds: ['/discord', '/discordlink status', '/discordlink test', '/discordlink reload'] },
  { id: 'scripts', name: 'Scripts', rep: 'Skript', aka: 'skript sk script denizen custom command', cat: 'ops', rel: ['basics', 'login'],
    th: 'เขียนสคริปต์ .sk แบบ Skript: คำสั่งเอง event ตัวแปร และเมนูหีบ',
    en: 'Write .sk scripts in Skript style: custom commands, events, variables and chest menus.',
    cmds: ['/sk reload', '/sk list', '/sk enable', '/sk disable'] },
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

const TEXT = {
  // English is the language index.html is written in; these are the strings only the script shows.
  en: {
    rel_less: 'Show fewer',
    dl_one: 'Download',
    more: 'Details →',
    copied: 'Copied',
    instead: 'instead of',
    native: 'Native library: no sandbox permissions; the build must match your Pumpkin release exactly.',
    wasm: 'WASM plugin, runs in Pumpkin\'s sandbox. Data lives in',
    miss: 'No match for that name yet',
    console_resume: 'Resume',
    shelf_all: (n) => `${n} plugins ready to drop in`,
    shelf_filtered: (shownCount, total) => `Showing ${shownCount} of ${total} plugins`,
    q_placeholder: 'LuckPerms, WorldEdit, EssentialsX…',
    shelf_q_placeholder: 'Filter by name, command or Paper plugin…',
  },
  th: {
    nav_plugins: 'ปลั๊กอิน',
    nav_dl: 'ดาวน์โหลด',
    nav_install: 'วิธีลง',
    news_new: 'มาใหม่',
    news_link: 'ดูมีอะไรใหม่',
    eyebrow: 'สำหรับ Pumpkin 0.2.2 · Minecraft 26.3 · รุ่น 0.10.1',
    lede: 'ปลั๊กอิน .jar ของ Paper ใช้กับ Pumpkin ไม่ได้ ชุดนี้เขียนใหม่ทั้งหมดด้วย Rust ให้ทำงานแทนตัวที่คุณคุ้นเคย ด้วยคำสั่งชุดเดิม',
    cta_zip: 'ดาวน์โหลดทั้งชุด',
    cta_browse: 'ดูปลั๊กอินทั้งหมด',
    finder_label: 'เคยใช้ตัวไหนบน Paper?',
    finder_idle: 'พิมพ์ชื่อ แล้วจะบอกตัวที่ใช้แทน',
    console_pause: 'พัก',
    console_resume: 'เล่นต่อ',
    console_replay: 'เริ่มใหม่',
    console_hint: 'กดชื่อปลั๊กอินใน log เพื่อดูรายละเอียดได้ทันที',
    shelf_title: 'เลือกดูทีละตัว',
    none: 'ไม่มีตัวที่ตรงกับคำนี้',
    none_reset: 'แสดงปลั๊กอินทั้งหมด',
    rel_title: 'ดาวน์โหลดและประวัติรุ่น',
    rel_sub: 'โหลดทั้งชุดเป็นไฟล์ zip เดียว หรือกดการ์ดแต่ละตัวเพื่อโหลดแยกไฟล์ได้',
    rel_latest: 'รุ่นล่าสุด',
    rel_zip: 'ดาวน์โหลดทั้งชุด (.zip)',
    rel_github: 'หน้า release บน GitHub',
    fact_plugins: 'ปลั๊กอิน',
    fact_zip: 'ไฟล์รวม',
    fact_license: 'เปิดซอร์ส',
    follow: 'รับแจ้งเตือนเมื่อมีรุ่นใหม่:',
    follow_gh: 'กด Watch → Releases บน GitHub',
    rel_note: 'ในไฟล์ zip มีไฟล์ปลั๊กอินทุกตัว ตัวอย่าง pumpkin.toml ที่ให้สิทธิ์ครบ และ SHA256SUMS · ต้องใช้กับ Pumpkin 0.2.2+26.3-26.60 · Pregen เป็นไฟล์สำหรับ Linux x86-64 เท่านั้น · จะเลือกโหลดทีละตัวก็ได้ที่การ์ดของแต่ละตัว',
    rel_more: 'ดูรุ่นเก่าทั้งหมด',
    install_title: 'ลงได้สองทาง',
    install_sub: 'ปลั๊กอิน Rust ชุดเดียวกันทั้งหมด กดติดตั้งในแผงของ MCSV หรือโหลดไปวางในเซิร์ฟของคุณเอง',
    way1_tag: 'เซิร์ฟที่เช่ากับ MCSV',
    way1_title: 'กดปุ่มเดียว',
    way1_a: 'เปิดหน้าเซิร์ฟ Pumpkin แล้วเข้าเมนู ปลั๊กอิน',
    way1_b: 'กด ติดตั้ง ที่ตัวที่ต้องการ หรือบอก AI ในหน้าเซิร์ฟให้ลงให้',
    way1_c: 'รีสตาร์ตเซิร์ฟ 1 ครั้ง ระบบอัปเดตรุ่นใหม่ให้เองทุกครั้งที่เปิดเซิร์ฟ',
    way1_btn: 'เช่าเซิร์ฟ Pumpkin ที่ MCSV',
    way2_tag: 'เซิร์ฟ Pumpkin ของคุณเอง',
    way2_title: 'ดาวน์โหลดแล้ววาง',
    way2_a: 'ดาวน์โหลดทั้งชุดหรือทีละตัวจากหน้านี้ (หรือ build เองจากซอร์สบน GitHub)',
    way2_b: 'วางไฟล์ในโฟลเดอร์ plugins/ แล้วให้สิทธิ์ใน pumpkin.toml',
    way2_c: 'รีสตาร์ต แล้ว console จะขึ้น Loaded &lt;ชื่อ&gt;',
    way2_btn: 'อ่านวิธีบน GitHub',
    foot_a: 'ทำโดย',
    foot_b: 'เปิดซอร์สแบบ MIT',
    foot_c: 'ชื่ออย่าง LuckPerms หรือ WorldEdit เป็นของโครงการนั้น ๆ เราเอ่ยถึงเพื่อบอกว่าแต่ละตัวทำงานแทนอะไร ไม่ได้เกี่ยวข้องกัน',
    rep: 'ใช้แทน',
    works_with: 'ใช้ร่วมกับ',
    cmds: 'คำสั่งหลัก',
    toml: 'สิทธิ์ใน pumpkin.toml',
    copy: 'กดเพื่อคัดลอก',
    h1a: 'เรามี',
    h1b: 'Plugins',
    h1c: 'สำหรับ <em>PumpkinMC</em>',
    h1d: 'เขียนด้วย <em class="rust">Rust</em>',
    rel_less: 'ย่อรายการ',
    dl_one: 'ดาวน์โหลด',
    more: 'รายละเอียด →',
    copied: 'คัดลอกแล้ว',
    instead: 'แทน',
    native: 'เป็น native library: ไม่ต้องให้สิทธิ์ sandbox แต่ไฟล์ต้องตรงกับรุ่นของ Pumpkin ที่ใช้พอดี',
    wasm: 'เป็นปลั๊กอิน WASM ทำงานใน sandbox ของ Pumpkin ข้อมูลอยู่ที่',
    miss: 'ยังไม่มีตัวที่ตรงกับชื่อนี้',
    shelf_all: (n) => `พร้อมใช้งาน ${n} ปลั๊กอิน`,
    shelf_filtered: (shownCount, total) => `แสดง ${shownCount} จาก ${total} ปลั๊กอิน`,
    q_placeholder: 'เช่น LuckPerms, WorldEdit, EssentialsX…',
    shelf_q_placeholder: 'ค้นหาชื่อปลั๊กอิน คำสั่ง หรือชื่อฝั่ง Paper…',
  },
};

const $ = (id) => document.getElementById(id);
const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
let lang = 'en';
try { lang = localStorage.getItem('lang') === 'th' ? 'th' : 'en'; } catch { /* private window */ }
let cat = 'all';
let shelfQuery = '';

// English is the page as written in index.html; keep it so switching back needs no reload.
document.querySelectorAll('[data-i18n]').forEach((node) => { TEXT.en[node.dataset.i18n] ??= node.innerHTML; });
const t = (key) => TEXT[lang][key] ?? TEXT.en[key] ?? key;

function el(tag, cls, text) {
  const node = document.createElement(tag);
  if (cls) node.className = cls;
  if (text != null) node.textContent = text;
  return node;
}

const byId = new Map(PLUGINS.map((p) => [p.id, p]));
const catLabel = (id) => (CATS.find((c) => c.id === id) || CATS[0])[lang];

/* ---------- cards ---------- */
const cards = new Map();
function buildGrid() {
  const grid = $('grid');
  PLUGINS.forEach((p, i) => {
    const card = el('button', 'card in-view');
    card.type = 'button';
    card.style.setProperty('--d', `${(i % 4) * 0.05}s`);
    const top = el('div', 'card-top');
    const iconBox = el('span', 'card-icon');
    const img = el('img');
    img.src = `img/${p.id}.webp`; img.alt = ''; img.width = 68; img.height = 68; img.loading = 'lazy';
    iconBox.append(img);
    top.append(iconBox, el('span', p.native ? 'badge native' : 'badge', p.native ? 'NATIVE' : 'WASM'));
    const rep = el('span', 'rep');
    const foot = el('span', 'card-foot');
    foot.append(el('code', 'card-cmd', p.cmds[0] || ''), el('span', 'more'));
    card.append(top, el('h3', '', p.name), rep, el('p'), foot);
    card.addEventListener('click', () => openSheet(p));
    card.addEventListener('pointermove', (e) => tilt(card, e));
    card.addEventListener('pointerleave', () => { card.style.setProperty('--rx', '0deg'); card.style.setProperty('--ry', '0deg'); });
    grid.append(card);
    cards.set(p.id, card);
  });
  if ('IntersectionObserver' in window && !calm) {
    const seen = new IntersectionObserver((entries) => entries.forEach((e) => {
      if (!e.isIntersecting) return;
      e.target.classList.add('seen');
      setTimeout(() => e.target.classList.add('live'), 700);
      seen.unobserve(e.target);
    }), { rootMargin: '0px 0px -6% 0px' });
    cards.forEach((c) => seen.observe(c));
  } else {
    cards.forEach((c) => c.classList.add('seen', 'live'));
  }
}

function tilt(card, e) {
  if (calm || e.pointerType === 'touch') return;
  const r = card.getBoundingClientRect();
  const x = (e.clientX - r.left) / r.width, y = (e.clientY - r.top) / r.height;
  card.style.setProperty('--mx', `${x * 100}%`);
  card.style.setProperty('--my', `${y * 100}%`);
  card.style.setProperty('--ry', `${(x - 0.5) * 3.8}deg`);
  card.style.setProperty('--rx', `${(0.5 - y) * 3.4}deg`);
}

const plain = (s) => s.toLowerCase().replace(/[^a-z0-9ก-๙]/g, '');

function matchesShelf(p, q) {
  if (!q) return true;
  const hay = [p.name, p.id, p.rep, p.aka, p.th, p.en, p.cmds.join(' ')];
  return hay.some((s) => plain(s).includes(q));
}

function paintCards() {
  const q = plain(shelfQuery);
  let visible = 0;
  PLUGINS.forEach((p) => {
    const card = cards.get(p.id);
    const rep = card.querySelector('.rep');
    rep.textContent = `${t('instead')} `;
    rep.append(el('b', '', p.rep));
    card.querySelector('p').textContent = p[lang];
    card.querySelector('.more').textContent = t('more');
    const show = (cat === 'all' || p.cat === cat) && matchesShelf(p, q);
    card.classList.toggle('gone', !show);
    if (show) {
      visible += 1;
      card.classList.add('seen', 'live');
    }
  });
  $('none').hidden = visible > 0;
  $('shelf-count').textContent = (cat === 'all' && !q)
    ? t('shelf_all')(PLUGINS.length)
    : t('shelf_filtered')(visible, PLUGINS.length);
}

/* ---------- category chips ---------- */
function buildChips() {
  const box = $('chips');
  box.textContent = '';
  CATS.forEach((c) => {
    const n = c.id === 'all' ? PLUGINS.length : PLUGINS.filter((p) => p.cat === c.id).length;
    const chip = el('button', 'chip', c[lang]);
    chip.type = 'button'; chip.setAttribute('role', 'tab'); chip.setAttribute('aria-selected', String(c.id === cat));
    chip.append(el('small', '', String(n)));
    chip.addEventListener('click', () => { cat = c.id; buildChips(); paintCards(); });
    box.append(chip);
  });
}

/* ---------- "what did you use on Paper?" ---------- */
function find(query) {
  const q = plain(query);
  if (q.length < 2) return [];
  return PLUGINS.filter((p) => [p.name, p.id, p.rep, p.aka].some((s) => s.split(/[\s/]+/).some((w) => plain(w).startsWith(q)) || plain(s).includes(q)));
}

function answer() {
  const out = $('answer');
  const query = $('q').value;
  cards.forEach((c) => c.classList.remove('hit'));
  if (plain(query).length < 2) { out.textContent = t('finder_idle'); return; }
  const hits = find(query).slice(0, 3);
  out.textContent = '';
  if (!hits.length) { out.textContent = t('miss'); return; }
  hits.forEach((p) => {
    const go = el('button', 'hit-pill');
    go.type = 'button';
    const img = el('img');
    img.src = `img/${p.id}.webp`; img.alt = ''; img.width = 24; img.height = 24;
    go.append(img, el('span', '', p.name), el('small', '', p.rep.split('/')[0].trim()));
    go.addEventListener('click', () => openSheet(p));
    out.append(go);
    cards.get(p.id).classList.add('hit');
  });
}

/* ---------- detail sheet ---------- */
let shown = null;
function toml(p) {
  return `[plugins.overrides.${p.id}]\nallowed_permissions = [${BASE.concat(p.extra || []).map((s) => `"${s}"`).join(', ')}]`;
}

function openSheet(p, push = true) {
  shown = p;
  const idx = PLUGINS.indexOf(p);
  $('sheet-pos').textContent = `${idx + 1} / ${PLUGINS.length}`;
  $('sheet-img').src = `img/${p.id}.webp`;
  const kind = $('sheet-kind');
  kind.textContent = p.native ? 'NATIVE' : 'WASM';
  kind.className = p.native ? 'badge native' : 'badge';
  $('sheet-cat').textContent = catLabel(p.cat);
  $('sheet-name').textContent = p.name;
  $('sheet-rep').textContent = p.rep;
  $('sheet-text').textContent = p[lang];

  const relBox = $('sheet-rel');
  const relList = $('sheet-rel-list');
  relList.textContent = '';
  const rels = (p.rel || []).map((id) => byId.get(id)).filter(Boolean);
  relBox.hidden = rels.length === 0;
  rels.forEach((r) => {
    const chip = el('button', 'rel-chip');
    chip.type = 'button';
    const img = el('img');
    img.src = `img/${r.id}.webp`; img.alt = ''; img.width = 18; img.height = 18;
    chip.append(img, el('span', '', r.name));
    chip.addEventListener('click', () => openSheet(r));
    relList.append(chip);
  });

  const box = $('sheet-cmds');
  box.textContent = '';
  p.cmds.forEach((c) => {
    const b = el('button', 'cmd', c);
    b.type = 'button';
    b.addEventListener('click', () => {
      copy(c);
      b.classList.add('ok');
      setTimeout(() => b.classList.remove('ok'), 900);
    });
    box.append(b);
  });
  $('sheet-dl').href = download(fileOf(p));
  $('sheet-dl-text').textContent = `${t('dl_one')} ${fileOf(p)}`;
  $('sheet-dl-size').textContent = size(RELEASE.sizes[fileOf(p)]);
  $('sheet-toml').hidden = $('sheet-toml-title').hidden = !!p.native;
  $('sheet-toml-code').textContent = p.native ? '' : toml(p);
  $('sheet-copy-hint').textContent = t('copy');
  $('sheet-meta').textContent = p.native ? t('native') : `${t('wasm')} plugins/data/${p.id}/ · ${VERSION}`;
  const sheet = $('sheet');
  if (!sheet.open) sheet.showModal();
  if (push) history.replaceState(null, '', `#${p.id}`);
}

function stepSheet(delta) {
  if (!shown) return;
  const idx = (PLUGINS.indexOf(shown) + delta + PLUGINS.length) % PLUGINS.length;
  openSheet(PLUGINS[idx]);
}

function closeSheet() {
  shown = null;
  if ($('sheet').open) $('sheet').close();
  history.replaceState(null, '', location.pathname);
}

async function copy(text) {
  try { await navigator.clipboard.writeText(text); } catch { return; }
  const toast = $('toast');
  toast.textContent = `${t('copied')}: ${text.split('\n')[0]}`;
  toast.classList.add('on');
  clearTimeout(copy.timer);
  copy.timer = setTimeout(() => toast.classList.remove('on'), 1600);
}

/* ---------- downloads and version history ---------- */
function size(bytes) {
  if (!bytes) return '';
  return bytes >= 1048576 ? `${(bytes / 1048576).toFixed(1)} MB` : `${Math.max(1, Math.round(bytes / 1024))} KB`;
}
function day(iso) {
  const when = new Date(`${iso}T12:00:00Z`);
  return when.toLocaleDateString(lang === 'th' ? 'th-TH-u-ca-gregory' : 'en-US', { day: 'numeric', month: 'short', year: 'numeric' });
}
let allReleases = false;
function paintReleases() {
  const zip = download(RELEASE.zip);
  const zipSize = size(RELEASE.sizes[RELEASE.zip]);
  $('hero-zip').href = zip;
  $('hero-ver').textContent = RELEASE.version;
  $('latest-zip').href = zip;
  $('latest-zip-size').textContent = zipSize;
  $('fact-count').textContent = String(PLUGINS.length);
  $('fact-size').textContent = zipSize;
  $('latest-gh').href = `${GH}/releases/tag/${RELEASE.tag}`;
  $('latest-ver').textContent = `v${RELEASE.version}`;
  $('latest-date').textContent = day(RELEASE.date);
  $('latest-text').textContent = HISTORY[0][lang];
  const list = $('timeline');
  list.textContent = '';
  list.classList.toggle('all', allReleases);
  HISTORY.forEach((r, i) => {
    const item = el('li', i < SHOWN_RELEASES ? 'rel' : 'rel older');
    const top = el('div', 'rel-top');
    top.append(el('span', 'rel-v', r.v), el('span', 'rel-d', day(r.d)));
    item.append(top, el('p', '', r[lang]));
    list.append(item);
  });
  $('more-rel').textContent = t(allReleases ? 'rel_less' : 'rel_more');
}

/* ---------- "new release" notice ---------- */
const NEWS_DAYS = 30;
const SEEN_KEY = 'seen-release';
function seenRelease() {
  try { return localStorage.getItem(SEEN_KEY); } catch { return null; }
}
function isNews() {
  const age = (Date.now() - Date.parse(`${RELEASE.date}T00:00:00Z`)) / 86400000;
  return age < NEWS_DAYS && seenRelease() !== RELEASE.version;
}
function paintNews() {
  const on = isNews();
  $('news').hidden = !on;
  $('nav-dl').classList.toggle('unseen', on);
  $('news-ver').textContent = `v${RELEASE.version}`;
  $('news-what').textContent = HISTORY[0][lang];
}
function markSeen(animate) {
  try { localStorage.setItem(SEEN_KEY, RELEASE.version); } catch { /* private window */ }
  $('nav-dl').classList.remove('unseen');
  const bar = $('news');
  if (bar.hidden) return;
  if (!animate || calm) { bar.hidden = true; return; }
  bar.classList.add('out');
  bar.addEventListener('animationend', () => { bar.hidden = true; bar.classList.remove('out'); }, { once: true });
}
function showWhatsNew() {
  markSeen(true);
  const card = document.querySelector('.latest');
  card.classList.remove('flash');
  void card.offsetWidth;
  card.classList.add('flash');
}

/* ---------- console in the hero: clickable loaded plugin names ---------- */
let consolePaused = false;
let consoleTimer = 0;
let consoleIdx = 0;

function runConsole() {
  const log = $('log');
  const stat = $('console-stat');
  const led = $('console-led');
  const toggleBtn = $('console-toggle');
  const stamp = () => new Date().toTimeString().slice(0, 8);

  const items = [
    { kind: 'text', html: '<span class="ok">INFO</span> Starting Pumpkin <span class="v">0.2.2</span> (Minecraft 26.3)', loaded: 0 },
    { kind: 'text', html: '<span class="ok">INFO</span> Loading plugins…', loaded: 0 },
    ...PLUGINS.map((p, idx) => ({ kind: 'plugin', plugin: p, loaded: idx + 1 })),
    { kind: 'text', html: '<span class="ok">INFO</span> Server is now running. Connect using port: <span class="v">25565</span>', loaded: PLUGINS.length },
    { kind: 'text', html: `<span class="ok">INFO</span> ${PLUGINS.length} plugins ready`, loaded: PLUGINS.length },
  ];

  const appendRow = (entry) => {
    const row = el('div', 'row');
    row.append(el('span', 't', stamp()));
    if (entry.kind === 'plugin') {
      const p = entry.plugin;
      row.append(el('span', 'ok', 'INFO'), document.createTextNode('Loaded '));
      const link = el('button', 'log-link', p.id);
      link.type = 'button';
      link.addEventListener('click', () => openSheet(p));
      row.append(link, document.createTextNode(' ('), el('span', 'v', VERSION), document.createTextNode(')'));
    } else {
      const span = el('span');
      span.innerHTML = entry.html;
      row.append(span);
    }
    log.append(row);
    while (log.childElementCount > 13) log.firstElementChild.remove();
    stat.textContent = `${entry.loaded}/${PLUGINS.length}`;
  };

  const schedule = (ms) => {
    clearTimeout(consoleTimer);
    if (calm || consolePaused) return;
    consoleTimer = setTimeout(step, ms);
  };

  const step = () => {
    if (consolePaused) return;
    appendRow(items[consoleIdx]);
    consoleIdx += 1;
    if (consoleIdx < items.length) {
      schedule(consoleIdx < 3 ? 480 : 165 + Math.random() * 145);
      return;
    }
    clearTimeout(consoleTimer);
    if (calm || consolePaused) return;
    consoleTimer = setTimeout(() => {
      if (consolePaused) return;
      log.textContent = '';
      consoleIdx = 0;
      step();
    }, 4800);
  };

  const replay = () => {
    clearTimeout(consoleTimer);
    consolePaused = false;
    led.classList.remove('paused');
    toggleBtn.setAttribute('aria-pressed', 'false');
    toggleBtn.textContent = t('console_pause');
    log.textContent = '';
    consoleIdx = 0;
    if (calm) {
      items.slice(-13).forEach(appendRow);
      return;
    }
    step();
  };

  toggleBtn.addEventListener('click', () => {
    if (calm) return;
    consolePaused = !consolePaused;
    led.classList.toggle('paused', consolePaused);
    toggleBtn.setAttribute('aria-pressed', String(consolePaused));
    toggleBtn.textContent = t(consolePaused ? 'console_resume' : 'console_pause');
    if (consolePaused) clearTimeout(consoleTimer);
    else {
      if (consoleIdx >= items.length) { log.textContent = ''; consoleIdx = 0; }
      schedule(180);
    }
  });
  $('console-replay').addEventListener('click', replay);

  if (calm) {
    items.slice(-13).forEach(appendRow);
    toggleBtn.hidden = true;
    return;
  }
  schedule(600);
}

/* ---------- language ---------- */
const TITLE_EN = document.title;
const TITLE_TH = `Pumpkin Plugins: เรามี ${PLUGINS.length} ปลั๊กอินสำหรับ PumpkinMC เขียนด้วย Rust | MCSV`;
function paintText() {
  document.documentElement.lang = lang;
  document.querySelectorAll('[data-i18n]').forEach((node) => { node.innerHTML = t(node.dataset.i18n); });
  $('lang').querySelectorAll('[data-lang]').forEach((b) => b.setAttribute('aria-pressed', String(b.dataset.lang === lang)));
  document.title = lang === 'th' ? TITLE_TH : TITLE_EN;
  $('q').placeholder = t('q_placeholder');
  $('shelf-q').placeholder = t('shelf_q_placeholder');
  const toggleBtn = $('console-toggle');
  if (toggleBtn) toggleBtn.textContent = t(consolePaused ? 'console_resume' : 'console_pause');
  buildChips();
  paintCards();
  paintReleases();
  paintNews();
  answer();
  if (shown) openSheet(shown, false);
}

/* ---------- interactive ticker: each plugin's art and name, twice so the loop has no seam ---------- */
function buildTicker() {
  const run = $('ticker');
  for (let pass = 0; pass < 2; pass += 1) {
    PLUGINS.forEach((p) => {
      const item = el('button', pass === 1 ? 'tick tick-dup' : 'tick');
      item.type = 'button';
      if (pass === 1) { item.tabIndex = -1; item.setAttribute('aria-hidden', 'true'); }
      const img = el('img');
      img.src = `img/${p.id}.webp`; img.alt = ''; img.width = 30; img.height = 30; img.loading = 'lazy';
      item.append(img, el('b', '', p.name));
      item.addEventListener('click', () => openSheet(p));
      run.append(item);
    });
  }
}

/* ---------- the sky: subtle voxel cubes drifting up ---------- */
function runSky() {
  const canvas = $('sky');
  const ctx = canvas.getContext('2d');
  const hues = [188, 258, 28]; // cyan, violet, pumpkin
  let w = 0, h = 0, cubes = [], px = 0, py = 0, raf = 0;
  const sizeCanvas = () => {
    const dpr = Math.min(devicePixelRatio || 1, 2);
    w = innerWidth; h = innerHeight;
    canvas.width = w * dpr; canvas.height = h * dpr;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    const n = Math.round(Math.min(30, (w * h) / 48000));
    cubes = Array.from({ length: n }, () => ({
      x: Math.random() * w, y: Math.random() * h, s: 6 + Math.random() * 16, v: 0.1 + Math.random() * 0.28,
      hue: hues[Math.floor(Math.random() * hues.length)], a: 0.06 + Math.random() * 0.16, ph: Math.random() * 6.28,
    }));
  };
  const face = (pts, fill) => {
    ctx.beginPath();
    ctx.moveTo(pts[0], pts[1]);
    for (let k = 2; k < pts.length; k += 2) ctx.lineTo(pts[k], pts[k + 1]);
    ctx.closePath();
    ctx.fillStyle = fill;
    ctx.fill();
  };
  const cube = (x, y, s, hue, a) => {
    const dx = s * 0.87, dy = s * 0.5;
    face([x, y - s, x + dx, y - dy, x, y, x - dx, y - dy], `hsla(${hue},92%,72%,${a})`);
    face([x - dx, y - dy, x, y, x, y + s, x - dx, y + dy], `hsla(${hue},82%,52%,${a})`);
    face([x + dx, y - dy, x, y, x, y + s, x + dx, y + dy], `hsla(${hue},78%,36%,${a})`);
  };
  const draw = (time) => {
    ctx.clearRect(0, 0, w, h);
    cubes.forEach((c) => {
      if (!calm) {
        c.y -= c.v;
        if (c.y < -40) { c.y = h + 40; c.x = Math.random() * w; }
      }
      const depth = c.s / 24;
      const sway = calm ? 0 : Math.sin(time / 2200 + c.ph) * 5;
      cube(c.x + sway + px * depth * 14, c.y + py * depth * 10, c.s, c.hue, c.a);
    });
    if (!calm) raf = requestAnimationFrame(draw);
  };
  addEventListener('resize', () => { sizeCanvas(); if (calm) draw(0); });
  addEventListener('pointermove', (e) => { px = e.clientX / w - 0.5; py = e.clientY / h - 0.5; }, { passive: true });
  document.addEventListener('visibilitychange', () => {
    cancelAnimationFrame(raf);
    if (!document.hidden && !calm) raf = requestAnimationFrame(draw);
  });
  sizeCanvas();
  draw(0);
}

/* ---------- the big number counts up ---------- */
function countUp() {
  const node = $('count');
  node.textContent = String(PLUGINS.length);
  if (calm) return;
  const end = PLUGINS.length, t0 = performance.now();
  const tick = (now) => {
    const k = Math.min(1, (now - t0) / 950);
    node.textContent = String(Math.round(end * (1 - (1 - k) ** 3)));
    if (k < 1) requestAnimationFrame(tick);
  };
  requestAnimationFrame(tick);
}

/* ---------- start ---------- */
buildGrid();
buildTicker();
paintText();
runConsole();
runSky();
countUp();

const topbar = $('topbar');
const onScroll = () => topbar.classList.toggle('stuck', scrollY > 12);
addEventListener('scroll', onScroll, { passive: true });
onScroll();

$('lang').addEventListener('click', (e) => {
  const pick = e.target.closest('[data-lang]');
  if (!pick || pick.dataset.lang === lang) return;
  lang = pick.dataset.lang;
  try { localStorage.setItem('lang', lang); } catch { /* private window */ }
  paintText();
});
$('more-rel').addEventListener('click', () => { allReleases = !allReleases; paintReleases(); });
$('news-close').addEventListener('click', () => markSeen(true));
$('news-link').addEventListener('click', showWhatsNew);
$('nav-dl').addEventListener('click', () => { if ($('nav-dl').classList.contains('unseen')) showWhatsNew(); });
$('hero-zip').addEventListener('click', () => markSeen(false));
$('latest-zip').addEventListener('click', () => markSeen(false));

if ('IntersectionObserver' in window) {
  const watch = new IntersectionObserver((entries) => {
    if (entries.some((e) => e.isIntersecting) && isNews()) { markSeen(true); watch.disconnect(); }
  }, { threshold: 0.4 });
  watch.observe(document.querySelector('.latest'));
}

$('q').addEventListener('input', answer);
$('finder-samples').addEventListener('click', (e) => {
  const btn = e.target.closest('[data-sample]');
  if (!btn) return;
  $('q').value = btn.dataset.sample;
  answer();
  $('q').focus();
});
$('finder').addEventListener('submit', (e) => {
  e.preventDefault();
  const first = find($('q').value)[0];
  if (first) openSheet(first);
});

$('shelf-q').addEventListener('input', (e) => {
  shelfQuery = e.target.value;
  paintCards();
});
$('none-reset').addEventListener('click', () => {
  cat = 'all';
  shelfQuery = '';
  $('shelf-q').value = '';
  buildChips();
  paintCards();
});

$('sheet-prev').addEventListener('click', () => stepSheet(-1));
$('sheet-next').addEventListener('click', () => stepSheet(1));
$('sheet-close').addEventListener('click', closeSheet);
$('sheet').addEventListener('click', (e) => { if (e.target === $('sheet')) closeSheet(); });
$('sheet').addEventListener('close', () => { shown = null; history.replaceState(null, '', location.pathname); });
$('sheet-toml').addEventListener('click', () => {
  if (!shown) return;
  copy(toml(shown));
  $('sheet-copy-hint').textContent = t('copied');
  setTimeout(() => { $('sheet-copy-hint').textContent = t('copy'); }, 1400);
});
document.addEventListener('keydown', (e) => {
  if (!shown || !$('sheet').open) return;
  if (e.key === 'ArrowLeft') { e.preventDefault(); stepSheet(-1); }
  else if (e.key === 'ArrowRight') { e.preventDefault(); stepSheet(1); }
});

const linked = PLUGINS.find((p) => `#${p.id}` === location.hash);
if (linked) openSheet(linked, false);
