<p align="center">
  <a href="https://pk-plugin.mcsv.me/"><img src="../site/og.jpg" alt="Pumpkin Plugins รวมปลั๊กอิน Rust ฟรี 52 ตัวสำหรับ PumpkinMC พร้อมภาพบ้านฟักทองบนเกาะลอย" width="900"></a>
</p>

<h1 align="center">MCSV Pumpkin plugins</h1>

<p align="center">
  ปลั๊กอิน 52 ตัวสำหรับ <a href="https://github.com/Pumpkin-MC/Pumpkin">Pumpkin</a> เซิร์ฟเวอร์ Minecraft Java ที่เขียนด้วย Rust
</p>

<p align="center">
  <a href="https://github.com/artmasster/pumpkin-plugins/releases/latest"><img alt="ดาวน์โหลดรุ่นล่าสุด" src="https://img.shields.io/github/v/release/artmasster/pumpkin-plugins?style=for-the-badge&label=Download&color=f97316"></a>
  &nbsp;
  <a href="https://pk-plugin.mcsv.me/"><img alt="ดูปลั๊กอินทั้งหมดที่ pk-plugin.mcsv.me" src="https://img.shields.io/badge/Browse-pk--plugin.mcsv.me-1f2937?style=for-the-badge"></a>
</p>

<p align="center">
  <img alt="Pumpkin 0.2.2" src="https://img.shields.io/badge/Pumpkin-0.2.2-f97316">
  <img alt="Minecraft 26.3" src="https://img.shields.io/badge/Minecraft-26.3-62b47a">
  <img alt="Rust และ WASM" src="https://img.shields.io/badge/Rust-WASM-dea584">
  <img alt="สัญญาอนุญาต MIT" src="https://img.shields.io/badge/License-MIT-blue">
  <a href="https://mcsv.me"><img alt="พัฒนาโดย MCSV" src="https://img.shields.io/badge/Made%20by-MCSV-f472b6"></a>
</p>

<p align="center">
  <a href="../README.md">English</a> · <b>ไทย</b> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a>
</p>

---

ปลั๊กอิน `.jar` ของ Paper และ Spigot ใช้กับ Pumpkin ไม่ได้ ปลั๊กอินแต่ละตัวในนี้จึงทำหน้าที่แทนปลั๊กอินที่เจ้าของเซิร์ฟคุ้นเคย และใช้คำสั่งเดียวกันในจุดที่สมเหตุสมผล ทุกตัวเขียนใหม่ทั้งหมดด้วย Rust สำหรับ plugin API ของ Pumpkin ไม่มีโค้ดของปลั๊กอินที่มันใช้แทนอยู่ข้างใน

พัฒนาโดย [MCSV](https://mcsv.me) ผู้ให้บริการเซิร์ฟเวอร์เกม และใช้งานอยู่บนเซิร์ฟ Pumpkin ของ MCSV ทุกตัวใช้กับเซิร์ฟ Pumpkin ที่คุณเปิดเองได้ด้วย

> **สถานะ:** ยังไม่ถึง 1.0 เหมือน Pumpkin เอง build และทดสอบกับ Pumpkin `0.2.2+26.3-26.60` (Minecraft 26.3) ทุกรุ่นผ่าน unit test, บอททดสอบแบบไม่มีจอ และการทดสอบ console บนไบนารีเซิร์ฟเวอร์จริง การทดสอบกับ client เกมจริงยังมีไม่มาก อาจเจอจุดที่ยังไม่เรียบร้อย ถ้าเจอช่วยแจ้งด้วยครับ

## หน้าเว็บ

**[pk-plugin.mcsv.me](https://pk-plugin.mcsv.me/)** มีภาษาไทยและอังกฤษ ค้นหาด้วยชื่อปลั๊กอิน ชื่อไฟล์ `.jar` เดิมของ Paper หรือคำสั่งในเกมได้ บันทึกตัวที่สนใจไว้ในเบราว์เซอร์ คัดลอกสิทธิ์สำหรับ `pumpkin.toml` ตามรายการที่เลือก แชร์ลิงก์เฉพาะตัว หรือดาวน์โหลดแยกไฟล์และแบบ ZIP ได้

## ปลั๊กอิน

| | ปลั๊กอิน | ใช้แทน | ทำอะไร | คำสั่งหลัก |
|---|---|---|---|---|
| <img src="../site/img/basics.webp" alt="" width="40"> | `basics` | CMI / EssentialsX | บ้าน วาร์ป จุดเกิด tpa สุ่มวาร์ป ยศ แชต จดหมาย kit AFK ระบบเงินและการขายของ และเครื่องมือดูแลเซิร์ฟ (mute, tempban, warn, jail, freeze, vanish) | `/home` `/warp` `/spawn` `/tpa` `/rtp` `/kit` `/rank` `/balance` `/pay` · `/basics` ดูทั้งหมด |
| <img src="../site/img/perms.webp" alt="" width="40"> | `perms` | LuckPerms | กลุ่ม การสืบทอด weight track prefix และ suffix สิทธิ์ชั่วคราวและสิทธิ์แยกตามโลก wildcard ด้วยไวยากรณ์ `/lp` | `/lp user …` `/lp group …` `/lp creategroup` `/lp editor` |
| <img src="../site/img/login.webp" alt="" width="40"> | `login` | AuthMe | สมัครและล็อกอินด้วยรหัสผ่านบนเซิร์ฟ offline mode นำเข้ารหัสผ่านจาก AuthMe ได้ | `/register` `/login` `/changepassword` · แอดมิน `/auth` |
| <img src="../site/img/claims.webp" alt="" width="40"> | `claims` | GriefPrevention | จองที่ดินด้วยพลั่วทอง trust สามระดับ บล็อกจอง | `/claim` `/trust` `/untrust` `/claimslist` `/abandonclaim` |
| <img src="../site/img/blocklog.webp" alt="" width="40"> | `blocklog` | CoreProtect | บันทึกบล็อก กล่อง แชต และคำสั่ง มี inspector, lookup, rollback, restore, undo | `/co inspect` `/co lookup` `/co rollback u:name t:1h r:20` |
| <img src="../site/img/scripts.webp" alt="" width="40"> | `scripts` | Skript | ภาษาสคริปต์ไวยากรณ์แบบ Skript: คำสั่ง event ตัวแปร loop function เมนูกล่อง | `/sk reload` `/sk list` `/sk enable` `/sk disable` |
| <img src="../site/img/discordlink.webp" alt="" width="40"> | `discordlink` | DiscordSRV | ส่งแชตในเกมไปห้อง Discord และกลับ ผ่าน webhook หรือ token ของบอท | `/discord` · แอดมิน `/discordlink status` |
| <img src="../site/img/tablist.webp" alt="" width="40"> | `tablist` | TAB | header และ footer แบบเคลื่อนไหว prefix และลำดับตามกลุ่มใน tab และเหนือหัว sidebar | `/tablist reload` |
| <img src="../site/img/worldtools.webp" alt="" width="40"> | `worldtools` | WorldEdit | เลือกพื้นที่ด้วยขวานไม้ set, replace, กำแพง ทรงกระบอก ทรงกลม copy, paste, schematic, แปรง, undo | `//wand` `//set` `//replace` `//copy` `//paste` `//undo` |
| <img src="../site/img/monitor.webp" alt="" width="40"> | `monitor` | spark | ประวัติ TPS เวลาต่อ tick ping จำนวน entity รายงาน tick ช้า | `/tps` `/spark health` `/spark entities` |
| <img src="../site/img/cleaner.webp" alt="" width="40"> | `cleaner` | ClearLag | ล้างของบนพื้นตามรอบพร้อมเตือนก่อน จำกัด mob ต่อ chunk | `/cleaner now` `/cleaner check` (`/lagg`) |
| <img src="../site/img/motd.webp" alt="" width="40"> | `motd` | MiniMOTD / Maintenance | ข้อความในหน้ารายการเซิร์ฟแบบสลับไปมา และโหมดปิดปรับปรุง | `/maintenance on [30m]` `/maintenance off` |
| <img src="../site/img/worldmap.webp" alt="" width="40"> | `worldmap` | BlueMap / squaremap | แผนที่ 2D มองจากด้านบน วาดตามที่ผู้เล่นสำรวจ ปลั๊กอินเปิดเป็นเว็บแผนที่สดเองได้ หรือส่งออกเป็นไฟล์ HTML ไฟล์เดียว | `/worldmap render` `/worldmap web <port>` `/worldmap export` |
| <img src="../site/img/resourcepack.webp" alt="" width="40"> | `resourcepack` | Resource Pack Downloader / ForcePack | ส่ง resource pack ตอนเข้าเกม ได้หลาย pack แยกตามโลก บังคับใช้ได้ คำนวณ SHA-1 เอง | `/rp` `/rp list` `/rp send` |
| <img src="../site/img/skins.webp" alt="" width="40"> | `skins` | SkinsRestorer | skin บนเซิร์ฟ offline mode จากชื่อบัญชี Mojang หรือจากลิงก์รูป | `/skin <account>` `/skin url <link>` `/skin clear` |
| <img src="../site/img/placeholders.webp" alt="" width="40"> | `placeholders` | PlaceholderAPI | placeholder แบบ `%player_name%` ให้ปลั๊กอินตัวอื่นใช้ รวมค่าที่ปลั๊กอินเหล่านั้นส่งมาให้ | `/papi parse` `/papi list` |
| <img src="../site/img/imagemap.webp" alt="" width="40"> | `imagemap` | ImageOnMap | แปลงลิงก์รูปเป็นแผนที่ หรือโปสเตอร์จากแผนที่หลายแผ่น | `/tomap <link> [2x2]` `/imagemap list` |
| <img src="../site/img/customitems.webp" alt="" width="40"> | `customitems` | Oraxen / ItemsAdder / Nexo | ไอเท็มหน้าตาเฉพาะจาก config ไม่กี่บรรทัดกับรูปหนึ่งรูป: สร้างและส่ง resource pack เอง มีหน้าต่างคราฟ และ glyph ที่พิมพ์ลงในข้อความไหนก็ได้ | `/craft` · แอดมิน `/customitems` `/customitems give` `/customitems reload` |
| <img src="../site/img/models.webp" alt="" width="40"> | `models` | ModelEngine | โมเดลเคลื่อนไหวที่ทำใน Blockbench (`.bbmodel`): วางในโลก ใส่ให้สิ่งมีชีวิต หรือให้ผู้เล่นสวม ปลั๊กอินสร้างและส่ง resource pack เอง และมีช่องทางส่งข้อความให้ปลั๊กอินอื่นสั่งงาน | `/models place` `/models attach` `/models play` `/models list` |
| <img src="../site/img/mobs.webp" alt="" width="40"> | `mobs` | MythicMobs | mob กำหนดเองจาก config ไม่กี่บรรทัด: พลังชีวิต ดาเมจ ความเร็ว ขนาด พฤติกรรม อุปกรณ์ skill ที่ทำงานตามเวลาหรือตอนโดนตี ของดรอป boss bar และจุดเกิด ใส่โมเดลได้เมื่อลง Models | `/mobs spawn` `/mobs spawner add` `/mobs list` `/mobs near` |
| <img src="../site/img/regions.webp" alt="" width="40"> | `regions` | WorldGuard | พื้นที่ของแอดมิน (กล่อง และ `__global__` ต่อโลก) พร้อม flag: สร้าง ใช้ของ pvp ดาเมจและการเกิดของ mob ระเบิด ไฟลาม การเข้า ทิ้งของ ดาเมจตก อมตะ ความหิว ข้อความต้อนรับและลา มี priority สมาชิก และเจ้าของ | `/rg pos1` `/rg pos2` `/rg define` `/rg flag` `/rg addmember` `/rg list` |
| <img src="../site/img/chatguard.webp" alt="" width="40"> | `chatguard` | ChatControl | คำหยาบไทยและอังกฤษ มองทะลุช่องว่าง จุด ตัวซ้ำ ตัวเลขแทนตัวอักษร และวรรณยุกต์ไทย แล้วเซ็นเซอร์หรือบล็อก กันโฆษณา IP และโดเมน (ยกเว้น `allowed-domains`) พิมพ์เร็ว พิมพ์ซ้ำ ตะโกน ป้าย และลงโทษเมื่อครบจำนวนครั้ง | `/chatguard test <ข้อความ>` `/chatguard reload` |
| <img src="../site/img/npcs.webp" alt="" width="40"> | `npcs` | Citizens | NPC ที่เป็นสัตว์ของเกม (ไม่มี AI ตีไม่ตาย เงียบ) หรือใส่โมเดลของ Models หันหาผู้เล่น เดินตามจุด คลิกขวาแล้วส่งข้อความ สั่งคำสั่ง เปิดบทสนทนา เสนอเควสต์ หรือวาร์ป บทสนทนาเป็นข้อความในแชตพร้อมปุ่ม | `/npc create` `/npc select` `/npc action` `/npc dialog` `/npc path` `/npc list` |
| <img src="../site/img/furniture.webp" alt="" width="40"> | `furniture` | เฟอร์นิเจอร์ของ ItemsAdder / Nexo | เฟอร์นิเจอร์วางจากไอเท็ม (ของ CustomItems หรือของเกม) หันตามผู้เล่น 4, 8 หรือ 16 ทิศ นั่งได้ ทึบได้ ตีเพื่อเก็บคืน และเคารพที่ดินของ Claims | `/furniture give` `/furniture list` `/furniture info` `/furniture reload` |
| <img src="../site/img/cosmetics.webp" alt="" width="40"> | `cosmetics` | HMCCosmetics | ตู้เสื้อผ้า: หมวก ของติดหลัง และของลอยตามตัว (มีเชือกหรือไม่ก็ได้) จากโมเดลของ Models หรือ item model เช่นไอเท็มของ CustomItems หมวกอยู่ในช่องหมวกจริงและหลบให้หมวกเกราะ ต้องมี Models | `/cosmetics` (`/wardrobe`) `/cosmetics wear` `/cosmetics remove` |
| <img src="../site/img/crops.webp" alt="" width="40"> | `crops` | CustomCrops | ผักกำหนดเอง: ปลูกเมล็ดบนดินไร่แล้วโตทีละขั้นตามเวลา (ตั้งให้โตเฉพาะตอนดินเปียกได้) ใช้ bone meal เก็บเกี่ยว ปลูกซ้ำ ใช้ไอเท็มของ CustomItems และโมเดลของ Models เมื่อลงไว้ | `/crops list` `/crops info` `/crops near` `/crops reload` |
| <img src="../site/img/jobs.webp" alt="" width="40"> | `jobs` | Jobs Reborn | อาชีพที่ได้เงิน (ผ่าน Basics) และ xp จากการขุด วาง ฆ่า ตกปลา คราฟต์ เผา กิน และทำให้สัตว์เชื่อง เลเวลสูงได้มากขึ้น จ่ายรวมทุกไม่กี่วินาที | `/jobs` `/jobs join` `/jobs leave` `/jobs stats` `/jobs top` |
| <img src="../site/img/quests.webp" alt="" width="40"> | `quests` | Quests / BetonQuest | เควสต์ที่มีเป้าหมาย (การกระทำแบบเดียวกับที่ Jobs นับ คุยกับ NPC นำของมาส่ง) รางวัลเป็นของ เงิน หรือคำสั่ง มีเงื่อนไขก่อนรับ cooldown หรือทำซ้ำได้ รับจากหน้าต่างหรือจาก NPC | `/quests` `/quests accept` `/quests abandon` `/quests list` |
| <img src="../site/img/skills.webp" alt="" width="40"> | `skills` | mcMMO / AuraSkills | ทักษะที่เลเวลขึ้นจากการกระทำ ดรอปสองเท่าเข้ากระเป๋า ดาเมจเพิ่มตามเลเวล พร้อมอันดับและพลังรวม | `/skills` `/skills stats` `/skills top` |
| <img src="../site/img/clans.webp" alt="" width="40"> | `clans` | SimpleClans | แคลนมีแท็กและยศ (หัวหน้า รอง สมาชิก) เชิญด้วยปุ่มในแชต แชตแคลน บ้านแคลน กันตีพวกเดียวกัน และ `%clans_tag%` | `/clan create` `/clan invite` `/clan home` `/cc` `/clan list` |
| <img src="../site/img/market.webp" alt="" width="40"> | `market` | AuctionHouse | ผู้เล่นลงขายของในมือ ซื้อผ่านหน้าต่างยืนยัน คนขายได้เงินหัก `sales-tax` ตั้ง `listing-fee` ได้ ของหมดเวลากลับเข้ากล่อง | `/market` `/market sell <ราคา>` `/market mine` `/market box` (`/ah`) |
| <img src="../site/img/crates.webp" alt="" width="40"> | `crates` | CrazyCrates | บล็อกกล่องสุ่มเปิดด้วยกุญแจ: หน้าต่างหมุนแล้วหยุดที่รางวัลตามน้ำหนัก คลิกซ้ายดูรางวัลพร้อมโอกาส ป้ายลอย และโมเดลพร้อมท่าเปิด | `/crates set` `/crates key` `/crates preview` `/crates list` |
| <img src="../site/img/rewards.webp" alt="" width="40"> | `rewards` | DailyRewards / PlaytimeRewards | รางวัลรายวันต่อเนื่อง (ขาดวันเริ่มใหม่) รางวัลตามเวลาเล่น เตือนตอนเข้าเกมพร้อมปุ่มรับ นับวันตาม `utc-offset` | `/daily` `/daily claim` `/daily playtime` |
| <img src="../site/img/pets.webp" alt="" width="40"> | `pets` | MyPet | สัตว์เลี้ยงเดินตาม (วาร์ปตามเมื่อห่าง) ตีไม่ตาย ขี่ได้โดยบังคับด้วยปุ่มที่ผู้เล่นกด ตั้งชื่อได้ และใส่โมเดลของ Models ได้ | `/pets` `/pets call` `/pets dismiss` `/pets name` |
| <img src="../site/img/graves.webp" alt="" width="40"> | `graves` | GravesX | ตายแล้วของ 36 ช่อง เกราะ และมือรองเข้าหลุมศพที่จุดตาย เจ้าของได้คืนครบตำแหน่งเดิม คนอื่นเปิดได้หลัง `public-minutes` หลุมหายหลัง `expire-minutes` | `/graves` `/graves list all` `/graves tp` |
| <img src="../site/img/veinminer.webp" alt="" width="40"> | `veinminer` | VeinMiner / TreeCapitator | ย่อแล้วขุดแร่หรือตัดไม้ทั้งสายด้วยเครื่องมือที่ถูก สูงสุด `max-blocks` ของเข้ากระเป๋า เครื่องมือสึกทีละบล็อกและหยุดก่อนพัง เว้นที่ดินที่มีคนจอง | `/veinminer` (เปิดหรือปิดของตัวเอง) |
| <img src="../site/img/waypoints.webp" alt="" width="40"> | `waypoints` | SetWaypoints | บันทึกพิกัดส่วนตัว ดูทิศและระยะทางเหนือแถบไอเทม หรือส่งคำเชิญให้เพื่อนบันทึกจุดเดียวกัน | `/wp set <name>` `/wp list` `/wp show <name>` `/wp track <name>` |
| <img src="../site/img/playerwarps.webp" alt="" width="40"> | `playerwarps` | PlayerWarps | ให้ผู้เล่นสร้างจุดวาร์ปสาธารณะของตัวเอง เลือกจุดโปรด และตรวจพื้นที่ลงจอดก่อนเดินทาง | `/pw set <name>` `/pw list` `/pw visit <name>` `/pw mine` |
| <img src="../site/img/portals.webp" alt="" width="40"> | `portals` | AdvancedPortals | กำหนดพื้นที่ประตูและทางออกให้ผู้เล่นเดินผ่าน ตรวจปลายทางและกันวาร์ปวน | `/portal list` `/portal info <name>` `/portal pos1` `/portal pos2` |
| <img src="../site/img/parkour.webp" alt="" width="40"> | `parkour` | Parkour | สร้างสนามกระโดด บันทึกเวลาที่ดีที่สุดและดูอันดับรายสนาม ผู้เล่นต้องผ่านจุดตรวจตามลำดับ | `/parkour list` `/parkour info <name>` `/parkour start <name>` `/parkour stop` |
| <img src="../site/img/sleepvote.webp" alt="" width="40"> | `sleepvote` | Harbor/BetterSleeping | โหวตให้เช้าหรือหยุดฝน นับเฉพาะผู้มีสิทธิ์ในโลกหลักที่ไม่ได้อยู่ในโหมดผู้ชม | `/sleepvote status` `/sleepvote night` `/sleepvote clear` `/sleepvote cancel` |
| <img src="../site/img/polls.webp" alt="" width="40"> | `polls` | ServerPolls | ตั้งคำถามและตัวเลือกให้คนในเซิร์ฟโหวตคนละหนึ่งเสียง ปิดโพลแล้วดูผลรวมได้ | `/poll create 60 Next map? \| Forest \| Beach` `/poll status` `/poll vote 1` `/poll results` |
| <img src="../site/img/reports.webp" alt="" width="40"> | `reports` | AdvancedReports | แจ้งปัญหาถึงทีมงาน ติดตามเรื่องของตัวเอง ผู้ดูแลรับเรื่อง บันทึกผล และดูประวัติได้ | `/report <player> <reason>` `/report mine` `/reports list` `/reports take <id>` |
| <img src="../site/img/chatgames.webp" alt="" width="40"> | `chatgames` | ChatGames | เปิดเกมคิดเลขและพิมพ์คำในแชต ให้คะแนนคนตอบถูกคนแรกและจัดอันดับข้ามรอบ | `/chatgame status` `/chatgame answer <answer>` `/chatgame top` `/chatgame start math` |
| <img src="../site/img/leaderboards.webp" alt="" width="40"> | `leaderboards` | ajLeaderboards | จัดอันดับจากสถิติในเกม ทั้งเวลาเล่น การกำจัดมอนสเตอร์และผู้เล่น การตาย กระโดด และระยะเดิน | `/lb list` `/lb me` `/lb player <name>` `/lb top time` |
| <img src="../site/img/menus.webp" alt="" width="40"> | `menus` | DeluxeMenus | จัดไอคอนในเมนูช่องเก็บของ เปิดลิงก์ HTTPS หรือเรียกคำสั่งที่อนุญาตด้วยสิทธิ์ของผู้เล่น | `/menu` `/menu list` `/menu <name>` `/menu reload` |
| <img src="../site/img/pvpcontrol.webp" alt="" width="40"> | `pvpcontrol` | PvPManager | ให้ผู้เล่นเลือกเปิด PvP ทั้งสองฝ่ายก่อนตีโดยตรง และล็อกการสลับระหว่างต่อสู้ | `/pvp status` `/pvp on` `/pvp off` `/pvp status <player>` |
| <img src="../site/img/trade.webp" alt="" width="40"> | `trade` | TradeSystem | แลกของในมือกับผู้เล่นใกล้ตัว ดูรายการก่อนยืนยันทั้งคู่ ยกเลิกถ้าของเปลี่ยน | `/trade <player>` `/trade accept` `/trade status` `/trade confirm <id>` |
| <img src="../site/img/vaults.webp" alt="" width="40"> | `vaults` | PlayerVaultsX | เก็บของส่วนตัวได้ 27 ช่องตามค่าเริ่มต้น ฝากทั้งกองที่ถือและถอนตามหมายเลขช่อง | `/vault deposit` `/pv list` `/pv deposit <slot>` `/pv withdraw <slot>` |
| <img src="../site/img/redeem.webp" alt="" width="40"> | `redeem` | RedeemCodes | จัดแคมเปญโค้ดรางวัล ตั้งวันหมดอายุ จำนวนใช้รวมและต่อคน รับแต้ม หรือเพิ่มเงินผ่าน Basics | `/redeem <code>` `/redeem status` `/redeem claim` `/redeem reload` |
| <img src="../site/img/voting.webp" alt="" width="40"> | `voting` | VotingPlugin/NuVotifier | แสดงเว็บโหวต นับผลที่ยืนยันผ่าน NuVotifier v2 หรือคอนโซล ดูอันดับและรับเงินผ่าน Basics | `/vote list` `/vote status` `/vote top` `/vote claim` |
| <img src="../site/img/pregen.webp" alt="" width="40"> | `pregen` | Chunky | สร้างโลกล่วงหน้า หยุดพัก ทำต่อ และทำต่อหลังรีสตาร์ตได้ | `/pregen start` `/pregen pause` `/pregen continue` (`/chunky`) |

ชื่ออย่าง LuckPerms, WorldEdit หรือ CoreProtect เป็นของโปรเจกต์นั้น ๆ ที่เอ่ยถึงในนี้เพียงเพื่อบอกว่าปลั๊กอินแต่ละตัวทำหน้าที่อะไร ปลั๊กอินชุดนี้ไม่ได้เกี่ยวข้องกับโปรเจกต์เหล่านั้น และไม่ได้รับการรับรองจากโปรเจกต์เหล่านั้น

## ดาวน์โหลด

**[ดาวน์โหลดจาก release ล่าสุด](https://github.com/artmasster/pumpkin-plugins/releases/latest)** มีไฟล์แยกรายปลั๊กอิน หรือรวมทุกตัวใน zip เดียวพร้อม `pumpkin.toml.example` และ `SHA256SUMS` ไฟล์ใน release build แบบปิดเว็บแก้สิทธิ์ของ Perms (ดูด้านล่าง) ที่ [pk-plugin.mcsv.me](https://pk-plugin.mcsv.me/) ก็มีปุ่มดาวน์โหลดแยกของแต่ละตัว

## ติดตั้ง

ปลั๊กอิน 51 ตัวเป็น WASM component (`<id>.wasm`) ทำงานใน sandbox ของ Pumpkin ส่วน `pregen` เป็น native library (`libpregen.so`, Linux x86-64) เพราะ WASM API ของ Pumpkin โหลดหรือสร้าง chunk ไม่ได้

1. วางไฟล์ในโฟลเดอร์ `plugins/` ของเซิร์ฟ
2. ปลั๊กอิน WASM ต้องได้รับสิทธิ์ sandbox ใน `pumpkin.toml` ไม่อย่างนั้นเซิร์ฟจะถามใน console ทุกครั้งที่เปิด:

   ```toml
   [plugins.overrides.basics]
   allowed_permissions = ["fs.read.data", "fs.write.data"]
   ```

   ปลั๊กอิน WASM ทุกตัวต้องมี `fs.read.data` และ `fs.write.data` บางตัวต้องมีเพิ่ม:

   | ปลั๊กอิน | สิทธิ์เพิ่ม | เหตุผล |
   |---|---|---|
   | `perms`, `discordlink`, `resourcepack`, `skins`, `imagemap` | `http.outbound`, `network.dns` | เว็บแก้สิทธิ์, Discord, hash ของ pack, skin จาก Mojang, ดาวน์โหลดรูป |
   | `worldmap`, `customitems`, `models` | `network.tcp.bind` | เว็บแผนที่ในตัว และการให้ดาวน์โหลด resource pack ของ CustomItems กับ Models ถ้าไม่ได้สิทธิ์นี้ปลั๊กอินจะไม่ถูกโหลดเลย |
   | `voting` | `network.tcp.bind` | ใช้รับผล NuVotifier v2 หลังตั้งค่าเว็บและพอร์ต TCP เพิ่มเติม ค่าเริ่มต้นปิดตัวรับไว้ |

3. รีสตาร์ตเซิร์ฟ console จะพิมพ์ `Loaded <id> (<version>)` ของแต่ละตัว

ปลั๊กอินแต่ละตัวเก็บการตั้งค่าและข้อมูลไว้ที่ `plugins/data/<id>/` และเขียน `config.toml` ให้ตอนเปิดครั้งแรก ข้อความเป็นภาษาไทยเป็นค่าเริ่มต้น ตั้ง `language = "en"` ใน `config.toml` ของปลั๊กอินนั้นเพื่อใช้ภาษาอังกฤษ

`pregen` แบบ native ผูกกับ Pumpkin รุ่นเดียวแบบตรงตัว ใช้ build ที่ทำมาสำหรับ tag ของ Pumpkin ที่คุณใช้ หรือ build เองหลังเปลี่ยน tag ใน `Cargo.toml` ส่วนปลั๊กอิน WASM ยังโหลดได้บน Pumpkin รุ่นใหม่กว่า

## อัปเดตเป็น 0.12.0

[คู่มือปลั๊กอินใหม่ 15 ตัว](guide-0.12.th.md) มีวิธีตั้งค่า สิทธิ์ การกู้ข้อมูล และข้อจำกัด Vaults เก็บของในข้อมูลผู้เล่นของโลก ส่วน Voting และ Redeem ปิดการแจกรางวัลไว้ตอนเริ่มต้น

สำรอง ข้อมูลผู้เล่นในโลก `plugins/data/` และ `pumpkin.toml` ก่อนเปลี่ยนไฟล์ปลั๊กอินที่ใช้อยู่ แนะนำให้อัปเดต Basics, Market, Jobs และตัวอื่นที่ใช้เงินหรือไอเท็มร่วมกันให้เป็นรุ่นเดียวกัน คัดลอกเฉพาะสิทธิ์ของตัวที่ใช้จาก `pumpkin.toml.example` ไปใส่ในไฟล์ตั้งค่าเดิม

หากโหลด TOML ใหม่ไม่ผ่าน ปลั๊กอินจะใช้ค่าที่กำลังทำงานอยู่ต่อ ให้แก้ไฟล์แล้วสั่งโหลดใหม่ ถ้า Login, Claims, Regions หรือ Motd แจ้งว่าอ่านข้อมูลเดิมไม่ได้ ให้กู้ไฟล์นั้นจากสำเนาที่ใช้งานได้ แล้วใช้ `/auth reload`, `/claims reload`, `/rg reload` หรือ `/maintenance reload` ตามลำดับ การลบไฟล์ข้อมูลอาจทำให้บัญชีหรือสิทธิ์ที่ดินหายได้

## ควรรู้

- **ไม่มี tab-complete ของ argument** บน Pumpkin 0.2.2 suggestion ของคำสั่งจากปลั๊กอิน WASM ทำให้เซิร์ฟดับเมื่อ console เป็น terminal ปลั๊กอินชุดนี้จึงไม่ลงทะเบียน suggestion เลย
- **ข้อความเข้าและออกจากเกมไม่ถูกแก้** และหน้ารายการเซิร์ฟแสดงจำนวนผู้เล่นจริง เครื่องมือที่อ่าน `X joined the game` หรือผล ping ยังทำงานได้
- **เว็บแก้สิทธิ์ของ Perms** `/lp editor` ต้องมีบริการ editor ให้ต่อ build ปกติไม่มีและจะบอกไว้ คำสั่ง `/lp` ทำได้ทุกอย่างที่ editor ทำ ถ้าจะใช้บริการของคุณเอง ตั้ง `editor-url` ใน `plugins/data/perms/config.toml`: ปลั๊กอินจะส่ง `POST <url>/api/perms-editor` พร้อม session แบบ JSON และรอคำตอบ `{"code": "…"}` จากนั้น `GET <url>/api/perms-editor/<code>` คืนสิ่งที่เก็บไว้ MCSV มีบริการนี้ให้เซิร์ฟที่โฮสต์กับ MCSV
- **CustomItems** อธิบายไอเท็มใน `plugins/data/customitems/items/*.toml` วางรูปใน `textures/` และไฟล์อื่นของ pack ใน `pack/` แล้ว `/customitems reload` จะสร้าง `pack.zip` ผู้เล่นจะได้ pack เมื่อปลั๊กอินรู้ว่าไฟล์อยู่ที่ไหน: ตั้ง `pack.url` เป็นลิงก์ที่คุณฝากไฟล์ไว้ หรือตั้ง `pack.port` และ `pack.host` ให้ปลั๊กอินเปิดให้ดาวน์โหลดเอง สูตรคราฟทำในหน้าต่างของปลั๊กอินเอง (`/craft`) จากไอเท็มของเกมและไอเท็มกำหนดเองตัวอื่น เพราะโต๊ะคราฟบน Pumpkin 0.2.2 ให้ไอเท็มกำหนดเองไม่ได้ มันเก็บแค่ชนิดและจำนวนของผลลัพธ์ ไอเท็มแสดงหน้าตาตามที่ตั้งไว้เฉพาะบน client Java ยังไม่มีบล็อกและเฟอร์นิเจอร์
- **Models** วางโปรเจกต์ Blockbench (`.bbmodel` ที่บันทึกรูปไว้ในไฟล์) ใน `plugins/data/models/models/` แล้ว `/models reload` ตอนเปิดครั้งแรกจะเขียนตัวอย่างไว้ให้ลองด้วย `/models place example` กลุ่มของลูกบาศก์แต่ละกลุ่มกลายเป็น item display หนึ่งตัว แอนิเมชันชื่อ `idle`, `walk`, `hurt` และ `death` เล่นเอง กลุ่มชื่อ `h_...` หันตามที่สิ่งมีชีวิตมอง `tag_...` เป็นจุดที่แสดงชื่อ และลูกบาศก์ชื่อ `hitbox` คือส่วนที่คลิกได้ ลูกบาศก์ที่หมุนแบบที่ไฟล์โมเดลของเกมเก็บไม่ได้จะถูกแยกเป็นชิ้นของตัวเอง ส่วน mesh ไม่ถูกนำมาใช้ ผู้เล่นได้ pack แบบเดียวกับ CustomItems (`pack.url` หรือ `pack.port` กับ `pack.host`) เป็น pack ที่สอง โมเดลบนสิ่งมีชีวิตที่วางด้วยคำสั่งอยู่จนกว่าสิ่งมีชีวิตนั้นจะถูก unload ปลั๊กอินอื่นขอโมเดลได้ด้วยข้อความ JSON (ตารางอยู่เหนือ `fn ipc` ใน `models/src/plugin.rs`) กระดูกที่ขยับหนึ่งชิ้นใช้เวลาเซิร์ฟราว 6 ไมโครวินาที คุมได้ด้วย `update-interval`, `far-distance` และ `max-updates-per-tick` ใน `config.toml`
- **Mobs** อธิบาย mob ใน `plugins/data/mobs/mobs/*.toml` (ตอนเปิดครั้งแรกจะเขียนตัวอย่างไว้ให้): เป็นสิ่งมีชีวิตชนิดไหนของเกม ค่าต่าง ๆ `ai` สำหรับเปลี่ยนพฤติกรรม `hostile`, `equipment`, `drops`, `model` จากปลั๊กอิน Models และ `skills` ที่มี `on` (`spawn`, `hurt`, `death`, `timer <วินาที>`, `health <เปอร์เซ็นต์>`) กับรายการสิ่งที่จะ `do` (`message`, `sound`, `particle`, `damage`, `heal`, `effect`, `summon`, `leap`, `ignite`, `teleport`, `animation`, `command`) `/mobs spawn <mob>` สร้างหนึ่งตัว `/mobs spawner add <ชื่อ> <mob>` คอยเติม mob ในที่นั้นเมื่อมีผู้เล่นอยู่ใกล้ mob อยู่ได้ตราบที่มีผู้เล่นอยู่ในระยะ `despawn-range` และไม่ถูกเก็บข้ามการรีสตาร์ต แต่จุดเกิดถูกเก็บ Pumpkin 0.2.2 ไม่บอกว่าใครตีสิ่งมีชีวิต ของดรอปจึงเข้ากระเป๋าผู้เล่นที่อยู่ใกล้ mob ที่สุดตอนโดนตีครั้งสุดท้ายโดยตรง (`customitems:<id>` ให้ไอเท็มของ CustomItems) และของดรอปปกติของสิ่งมีชีวิตก็ยังหล่น
- **ปลั๊กอินสายเกมเพลย์** Npcs, Furniture, Crates, Pets, Jobs, Quests, Market, Graves, Rewards, Skills, Clans, VeinMiner, Regions, ChatGuard, Cosmetics และ Crops เขียน config ที่มีคำอธิบายหรือตัวอย่างไว้ใน `plugins/data/<id>/` ตอนเปิดครั้งแรก เงินใช้ของ Basics ข้อจำกัดของ Pumpkin 0.2.2: บทสนทนาของ NPC เป็นข้อความในแชตพร้อมปุ่ม เพราะหน้าจอ dialog ที่ปลั๊กอินส่งไม่ถึง client, ฆ่าด้วยธนูไม่นับใน Jobs, Quests และ Skills เพราะ event บอกลูกธนูไม่ใช่คนยิง, บล็อกที่ VeinMiner ขุดเพิ่มไม่ยิง event จึง Jobs, Skills และ BlockLog ไม่เห็น และไม่นับ Fortune, ปลั๊กอินทิ้งไอเท็มลงพื้นไม่ได้ ของจาก VeinMiner, Crops และรางวัลต่าง ๆ จึงเข้ากระเป๋าตรง
- **ปลั๊กอินคุยกันเองได้** เมื่อลงไว้ด้วยกัน: แชตของ Basics ไปถึง DiscordLink และ BlockLog และผ่าน ChatGuard ก่อน, Placeholders อ่านยอดเงินจาก Basics, prefix จาก Perms และแท็กจาก Clans, งานของ WorldTools ถูก BlockLog บันทึก, Jobs, Quests และ Skills นับการกระทำชุดเดียวกัน, NPC เสนอเควสต์ได้, Furniture, Crates, Cosmetics, Crops และ Pets ใช้ไอเท็มของ CustomItems และโมเดลของ Models, Furniture, Crops และ VeinMiner ตรวจสิทธิ์กับทั้ง Claims และ Regions ก่อนเปลี่ยนบล็อก และทุกตัวไม่ยุ่งกับผู้เล่นจนกว่า Login จะให้เข้า

## Build

```bash
rustup target add wasm32-wasip2
cargo test --workspace --exclude pregen && cargo test -p pregen --no-default-features
cargo build --release --target wasm32-wasip2 -p basics            # target/wasm32-wasip2/release/basics.wasm
RUST_MIN_STACK=33554432 cargo build --release -p pregen           # target/release/libpregen.so
```

รุ่นของ Pumpkin ถูกตรึงไว้ใน `Cargo.toml` ของ workspace ถ้าจะใช้ Pumpkin รุ่นใหม่กว่า ให้เปลี่ยน tag ทุกบรรทัดของ Pumpkin ในไฟล์นั้นแล้ว build ใหม่

| ที่อยู่ | คืออะไร |
|---|---|
| `<id>/` | crate ละหนึ่งปลั๊กอิน (`scripts-plugin/` คือ `scripts`) |
| `common/` | โค้ดใช้ร่วม: ข้อความสี ไฟล์ config และ state, HTTP ที่ไม่บล็อก tick, การส่งข้อความระหว่างปลั๊กอิน |
| `webserver/` | HTTP server ขนาดเล็กมากที่ทำงานจาก tick ของเซิร์ฟ: เว็บแผนที่ของ WorldMap และการให้ดาวน์โหลด pack ของ CustomItems กับ Models |
| `packfile/` | resource pack ในรูปรายการไฟล์และ zip ที่ห่อไว้ เนื้อหาเดิมได้ไบต์เดิม: ใช้ร่วมกันใน CustomItems และ Models |
| `scripts/example-model.py` | เขียนโมเดลตัวอย่างของ Models (`models/src/example.bbmodel`) พร้อมรูป |
| `scripts/particle-table.py` | เขียน `common/src/particles.rs` (ชื่อ particle) จากไฟล์ WIT ของ tag Pumpkin ที่ตรึงไว้ |
| `tools/mcbot/` | client Minecraft 26.3 แบบไม่มีจอสำหรับทดสอบ: เข้าเซิร์ฟ รันสคริปต์คำสั่งและการเดิน แล้วพิมพ์สิ่งที่เซิร์ฟส่งมา |
| `scripts/console-smoke.py` | พิมพ์คำสั่งลง console ของ Pumpkin ที่เป็น terminal จริง แบบเดียวกับที่แผงควบคุมโฮสติ้งรัน |
| `scripts/publish.sh` | ใช้ `--catalog-only` เพื่อตรวจชุดปลั๊กอินสาธารณะ `scripts/stage-build.py` ติดตั้งไฟล์ที่ผ่านการทดสอบก่อนสลับ manifest |
| `scripts/package-release.py` | จัดชุดดาวน์โหลดพร้อมตัวอย่างสิทธิ์และผลรวมตรวจสอบไฟล์ ทดสอบการจัดชุดและการเผยแพร่ในเครื่องได้ด้วย `python3 scripts/test-release.py` |
| `scripts/og-image.html`, `scripts/og-image.sh` | ต้นฉบับและตัว render ของภาพแชร์หน้าเว็บ (`site/og.jpg`) และไอคอน PNG |
| `site/` | หน้าเว็บ pk-plugin.mcsv.me ใช้ HTML, CSS และ JavaScript ภาพใน `site/img/` เป็นของ MCSV และไม่อยู่ใต้สัญญาอนุญาต MIT ฟอนต์ Playpen Sans Thai และ Sarabun ใช้ OFL (`site/fonts/license.txt`) |
| `docs/` | README นี้ฉบับภาษาไทย จีนตัวย่อ และญี่ปุ่น พร้อมภาพประกอบ |

## พัฒนาโดย MCSV

<table>
  <tr>
    <td width="96" align="center"><a href="https://mcsv.me"><img src="images/mcsv.webp" alt="MCSV" width="64"></a></td>
    <td>
      ปลั๊กอินชุดนี้พัฒนาและดูแลโดย <a href="https://mcsv.me"><b>MCSV</b></a> บริการเช่าเซิร์ฟเวอร์ Minecraft ในไทย<br>
      บน MCSV เซิร์ฟ Pumpkin สร้างเสร็จพร้อมเล่นในราว 30 วินาที คิดเงินเป็นรายวัน และติดตั้งปลั๊กอินทุกตัวในนี้ได้จากหน้า ปลั๊กอิน ของเซิร์ฟ
    </td>
  </tr>
</table>

## สัญญาอนุญาต

[MIT](../LICENSE) ภาพประจำปลั๊กอินใน `site/img/` และโลโก้ MCSV ใน `docs/images/` เป็นของ MCSV และไม่อยู่ใต้สัญญาอนุญาต MIT
