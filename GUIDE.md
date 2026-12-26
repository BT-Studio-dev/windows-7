# Make a Windows 7 Bootable USB using an Android Phone

**For: old HP PC showing `Non-System disk or disk error` + Android phone + Micro-USB cable**

---

## 1. What the PC error means

`Non-System disk or disk error — replace and strike any key when ready`

This means the PC's **hard disk is not bootable**: the hard disk is dead, unplugged, or has no operating system on it. That is why you want to install Windows 7 from USB — that is the right plan.

**First check:** enter the BIOS (press **Del**, **F2**, or **F10** repeatedly right after power-on) and look at whether the hard disk is listed.
- If the hard disk **is listed** → it is just missing an OS. The USB installer below will fix it.
- If the hard disk is **NOT listed** → the disk is dead. You need to replace it first; Windows 7 cannot install onto a dead disk.

---

## 2. The cable in your photo cannot do it alone

Your cable is **USB-A male → Micro-USB male**. It is a normal charge/sync cable.

- Phone → PC with this cable = MTP file transfer mode. **The PC BIOS cannot boot from a phone in MTP mode.**
- To make the phone itself act like a USB stick for the PC you would need the app **DriveDroid**, and DriveDroid **requires ROOT**, needs a phone kernel that supports USB Mass Storage emulation, and Windows ISOs often need CD-ROM emulation (custom kernel). On most phones this will not work. (See Option B below.)

So the reliable way needs **two cheap items**:

| Item | Why | Notes |
|---|---|---|
| **OTG adapter** (Micro-USB or USB-C — must match your phone's port) | Lets the phone act as host and control a USB stick | Very cheap (in Egypt roughly 30–80 EGP). Must be a **data** OTG adapter, not charge-only |
| **USB flash drive, 8 GB or bigger** | The Windows 7 installer target | All data on it will be erased. USB 2.0 is fine for this old PC |

---

## 3. Option A (recommended): OTG adapter + USB stick

### Step 1 — Download the Windows 7 ISO on the phone (about 3–4 GB, keep ~5 GB free)

Microsoft removed all public Windows 7 downloads (in 2020). The untouched original SP1 images are preserved on the Internet Archive:

- `https://archive.org/details/windows-7-ultimate-sp-1_202507` — Windows 7 Ultimate SP1, English, x86 + x64, original Microsoft media with checksums
- Similar archive items exist for Professional and Home Premium

**Warnings:**
- The ISO is **install media only** — you still need a real Windows 7 product key (usually on a sticker on the PC).
- AVOID "preactivated / autoactivated / activator" packs on the internet — they are modified and often contain malware. Use only untouched original ISOs and verify the SHA-1 checksum shown on the archive page.
- Windows 7 is **out of support since January 2020** (no security updates). Fine for an offline/old machine, risky for daily internet use.

Which ISO? Old PC with 2 GB RAM or less → **x86 (32-bit)**. 4 GB RAM or more → **x64 (64-bit)**.

### Step 2 — Flash the ISO to the USB stick from the phone

1. Connect the USB stick to the phone **through the OTG adapter**.
2. Install **ISO 2 USB** (Google Play, by Mixapplications). No root needed. It specifically supports Windows 7 → 11 installers and DOS tools.
3. Open the app, pick the ISO file, pick the USB drive.
4. Settings for this old HP (Legacy BIOS): **MBR** partition table + **NTFS** filesystem.
5. Start the write. Keep the app in the foreground and the phone awake until it finishes (a 4 GB ISO takes roughly 10–30 minutes depending on the stick). Eject safely when done.

(Alternative app: **EtchDroid** — free and open source, no root — but its FAQ warns that Windows ISOs use the UDF filesystem that many BIOSes cannot boot from USB, so for Windows use ISO 2 USB.)

### Step 3 — Boot the PC from the stick

1. Plug the finished USB stick into a **rear** USB port of the PC.
2. Power on and tap the boot-menu key: **F9** or **Esc** on HP (also try **F12**, **Del**, **F2** depending on brand).
3. Choose the USB drive (**USB-HDD** / the stick's name).
4. Windows 7 Setup starts. Install onto the hard disk. If Setup says it can't find a disk, go back to BIOS and check that the SATA controller is on **IDE/Compatibility** mode for this old machine.

---

## 4. Option B (no OTG adapter): DriveDroid — root users only

If the phone is **rooted**, DriveDroid can expose an ISO on the phone as a USB mass-storage device to the PC **using your existing cable**:

1. Install DriveDroid, grant root, follow its USB setup wizard.
2. Store the Windows 7 ISO on the phone, select the image, connect the phone to the PC with your USB-A → Micro-USB cable.
3. Boot the PC, pick the phone as boot device.

**Caveats:** requires root; depends on the phone's kernel supporting Mass Storage emulation; Windows ISOs may only boot if the phone supports **CD-ROM emulation** (usually needs a custom kernel). Most modern phones → use Option A instead.

---

## 5. Quick troubleshooting

| Problem | Fix |
|---|---|
| Boot menu doesn't show the USB | Wrong settings in ISO 2 USB — use **MBR + NTFS**; re-flash |
| `Non-System disk` still appears with stick plugged in | The stick isn't bootable or isn't selected — check boot order in BIOS, put USB first |
| Setup says "CD/DVD driver missing" | Use a different USB port (rear, USB 2.0), or re-flash with NTFS |
| BIOS shows no hard disk | Disk is dead/unplugged — replace the disk |
| Very slow install on 1 GB RAM | Use the **x86** ISO |

---

## 6. Stick flashed, but the PC still shows "Non-System disk or disk error"

That message is printed by a boot sector that has no operating system in it. With the USB stick plugged in, it means either the BIOS is still booting the blank hard disk, or it IS booting the stick but the stick was not made bootable correctly. Work through this in order:

### A. Make the BIOS actually try the USB stick

1. Power on and tap **Esc** or **F9** (HP). The stick's name (e.g. "SanDisk", "USB Hard Drive") must appear in the boot menu. If it does, select it directly — this overrides the hard disk.
2. If nothing USB appears: enter BIOS setup (**F10** on HP desktops), open **Boot Options / Boot Order**, put **USB-HDD / Removable Devices** first, and make sure **USB Legacy Support / USB Boot** is **Enabled**. Save (F10) and reboot.
3. Use a **rear USB 2.0 port** (black, not blue/USB 3.0). Remove all other USB devices. Try 2–3 different ports — some old BIOSes only boot from certain ports.
4. Smaller sticks boot more reliably on old BIOSes: 8–16 GB beats 64 GB+.

### B. Make sure the stick is really bootable

5. Re-flash with ISO 2 USB using this exact setup: partition scheme **MBR for Legacy BIOS** (NOT GPT/UEFI — an old HP will not boot a GPT stick) and filesystem **FAT32** (let the app auto-split the large `install.wim`). FAT32 boots on old BIOSes more reliably than NTFS. Keep the app in the foreground until it reaches 100%.
6. After flashing, open the stick on the phone: it should contain `boot`, `sources`, `setup.exe` and a `BOOTMGR`-type file. If it looks empty → the write failed; flash again. (If you chose NTFS, Android may refuse to read the stick — you can't verify it; prefer FAT32 so you can check.)
7. Verify the ISO itself: an untouched original is ≈ 3.1 GB (x64) / 2.6 GB (x86). Multi-edition "autoactivado" packs are modified and often have a broken boot structure — use the original archive ISO.

### C. One-shot diagnosis

8. Flash a small Linux ISO (e.g. **Alpine Linux**, ~60 MB, hybrid — boots on anything) to the same stick and try booting the PC:
   - **Linux boots** → BIOS and USB are fine; the problem is the Windows 7 stick structure → redo steps 5–6 with the original ISO.
   - **Same error** → this BIOS can't boot from this stick/port → try another port, then another (smaller) stick.

### D. Dead CMOS battery (very common on old machines)

**Symptoms:** BIOS date/time keeps resetting or is wildly wrong, and BIOS settings (boot order, USB options) don't survive a power-off. The coin cell (CR2032) is dead.

**Why it breaks USB boot:** at every cold start the BIOS reverts to defaults, so "USB Legacy Support / USB Boot" turns back off — the F9 menu still *lists* the stick, but selecting it silently falls back to the hard disk, which prints "Non-System disk or disk error".

**Fixes:**
1. **Session trick (do this now, before buying anything):** with the machine powered on, enter BIOS (F10), re-enable **USB Legacy Support / USB Boot**, press F10 to save — the machine reboots but stays powered. Settings survive a *warm* reboot even with a dead battery. Immediately tap **Esc/F9** and select the stick. If Windows Setup starts → the battery was the whole problem.
2. **Replace the battery (CR2032, ~20–30 EGP):** unplug the PC, pop the old coin cell off the motherboard, clip the new one in (+ side up). Then set the boot order once — it will finally stick, and USB boot will work every time.
3. Try every USB entry type the F9 menu offers (e.g. "USB Hard Drive" vs "USB Key") — on some BIOSes only one of them actually chains to the stick's boot sector.

### E. If USB boot still fails: the DVD fallback

If even the session trick doesn't work, this BIOS may simply not support USB-HDD boot. The era-correct path needs no USB boot at all:

- Burn the Windows 7 ISO to a **DVD-R** with any PC that has a DVD writer (Windows' built-in "Burn disc image", or ImgBurn) — a friend, office, or internet café can do this in 5 minutes.
- Boot the HP from its **internal optical drive** (set CD/DVD first in boot order — internal DVD boot works on these machines even with USB boot broken).
- Note: an **external USB DVD drive will NOT help** — it hits the same broken USB boot. It must be an internal IDE/SATA writer.

---

# بالعربية — عمل USB لتثبيت ويندوز 7 من موبايل أندرويد

## معنى رسالة الخطأ في الكمبيوتر
`Non-System disk or disk error` معناها إن **الهارد الداخلي لا يعمل أو مفيهوش نظام تشغيل**.
- ادخل الـ BIOS (اضغط **Del** أو **F2** أو **F10** بعد تشغيل الجهاز مباشرة) وشوف هل الهارد ظاهر ولا لأ.
- لو الهارد **مش ظاهر** = الهارد بايظ، لازم استبداله أولاً.

## الكيبل اللي في الصورة مش كافي
الكيبل ده (USB عادي إلى Micro-USB) كيبل شحن ونقل ملفات فقط — الكمبيوتر **مش ممكن يقلع (Boot)** من الموبايل بهذا الوضع. الحل يحتاج:

1. **محول OTG** (حسب منفذ الموبايل: Micro-USB أو Type-C) — رخيص جداً (تقريباً ٣٠–٨٠ جنيه). لازم يكون OTG **للبيانات** مش للشحن بس.
2. **فلاشة USB سعة 8 جيجا أو أكثر** (كل بياناتها هتتمسح).

## الخطوات

### 1) نزّل ملف ISO بتاع ويندوز 7 على الموبايل
- مايكروسوفت شالت تحميل ويندوز 7 من موقعها. النسخ الأصلية السليمة موجودة على Internet Archive:
  `https://archive.org/details/windows-7-ultimate-sp-1_202507`
- الحجم حوالي ٣–٤ جيجا — سيب مساحة ٥ جيجا فاضية في الموبايل.
- ⚠️ **ابعد عن أي نسخ "مفعّلة تلقائياً / autoactivado"** — دي نسخ معدّلة وفيها فيروسات غالباً.
- ⚠️ ملف ISO وسيلة تثبيت فقط — لسه محتاج **سيريال رقم ترخيص** حقيقي (غالباً موجود على ملصق على جسم الكمبيوتر).
- لو الرام أقل من أو يساوي 2 جيجا اختر **x86 (32 بت)**، لو 4 جيجا أو أكثر اختر **x64**.

### 2) اكتب الـ ISO على الفلاشة من الموبايل
1. وصّل الفلاشة في الموبايل عن طريق **محول OTG**.
2. نزّل تطبيق **ISO 2 USB** من جوجل بلاي (مش محتاج صلاحيات روت).
3. افتح التطبيق → اختر ملف الـ ISO → اختر الفلاشة.
4. الإعدادات المناسبة للكمبيوتر القديم: **MBR** + **NTFS**.
5. اضغط ابدأ وسيب التطبيق شغال في المقدمة لحد ما يخلص (من ١٠ لـ ٣٠ دقيقة تقريباً)، وبعدين افصل الفلاشة بأمان.

### 3) قلّع الكمبيوتر من الفلاشة
1. وصّل الفلاشة في **منفذ USB خلفي** في الكمبيوتر.
2. شغّل الجهاز واضغط باستمرار **F9** أو **Esc** (HP) — أو **F12 / Del / F2** حسب الماركة.
3. اختر الفلاشة من قائمة الإقلاع (**USB-HDD**)، وهيبدأ تثبيت ويندوز 7.
4. لو التثبيت مش شايف الهارد: ادخل BIOS وخلي وضع الـ SATA على **IDE/Compatibility**.

## بديل بدون محول OTG: تطبيق DriveDroid
- بينوّل الموبايل نفسه لفلاشة USB قدام الكمبيوتر بالكيبل اللي عندك — **بس يتطلب روت (Root)**، وبيشتغل صح على موبايلات معينة بس، وملفات ويندوز غالباً محتاجة دعم CD-ROM من الكيرنل. لو الموبايل مش مربوط روت → استخدم طريقة محول OTG، دي أضمن.

## ٦. الفلاشة اتعملت بس الكمبيوتر بيعرض نفس رسالة "Non-System disk"
الرسالة دي بتطلع من قطاع إقلاع مفيهوش نظام تشغيل. يعني إما الـ BIOS لسه بيقلع من الهارد الفاضي، أو بيقلع من الفلاشة نفسها لكن الفلاشة مش متعملة صح. اعمل الآتي بالترتيب:

### أ. خلي الـ BIOS يجرب الفلاشة فعلاً
1. شغّل الجهاز واضغط **Esc** أو **F9** (HP). لازم تظهر الفلاشة باسمها في قائمة الإقلاع — لو ظاهرة اختارها مباشرة.
2. لو مش ظاهرة: ادخل إعدادات الـ BIOS (**F10** في أجهزة HP المكتبية)، افتح **Boot Options / Boot Order**، خلي **USB-HDD** في المقدمة، واتأكد إن **USB Legacy Support / USB Boot** مفعّل (Enabled)، وبعدين احفظ واعمل إعادة تشغيل.
3. استخدم **منفذ USB خلفي 2.0** (أسود مش أزرق)، وافصل أي أجهزة USB تانية، وجرب ٢–٣ منافذ مختلفة.
4. الفلاشات الصغيرة بتقلع على الأجهزة القديمة بثبات أكتر: ٨–١٦ جيجا أحسن من ٦٤ جيجا وأكثر.

### ب. اتأكد إن الفلاشة قابلة للإقلاع فعلاً
5. اكتب الـ ISO تاني بتطبيق ISO 2 USB بالإعدادات دي بالظبط: **MBR for Legacy BIOS** (مش GPT/UEFI — الجهاز القديم مش هيقلع من GPT) + ملفات **FAT32** (سيب التطبيق يقسّم ملف install.wim الكبير تلقائياً). FAT32 بتقلع على الأجهزة القديمة أحسن من NTFS. سيب التطبيق شغال في المقدمة لحد ١٠٠٪.
6. بعد الكتابة، افتح الفلاشة على الموبايل: لازم يكون فيها مجلد `boot` ومجلد `sources` وملف `setup.exe` وملف إقلاع من نوع `BOOTMGR`. لو فاضية → الكتابة فشلت، اكتبها تاني. (لو اخترت NTFS الموبايل ممكن ما يقدرش يقرأ الفلاشة — عشان كده FAT32 أفضل عشان تقدر تتأكد.)
7. اتأكد إن ملف الـ ISO أصلي: النسخة الأصلية حوالي ٣٫١ جيجا (x64) أو ٢٫٦ جيجا (x86). النسخ المجمّعة "autoactivado" معدّلة وغالباً بنية الإقلاع فيها بايظة.

### ج. اختبار سريع يحدد المشكلة
8. اكتب نسخة لينكس صغيرة (مثلاً **Alpine Linux** حوالي ٦٠ ميجا — بتقلع على أي جهاز) على نفس الفلاشة وجرب الإقلاع:
   - **لينكس قلع** → الـ BIOS والـ USB سليمين والمشكلة في بنية فلاشة ويندوز → اعمل الخطوات ٥–٦ تاني بالـ ISO الأصلي.
   - **نفس الرسالة** → الـ BIOS مش قادر يقلع من الفلاشة/المنفذ ده → جرب منفذ تاني، وبعدين فلاشة أصغر.

### د. بطارية الـ CMOS بايظة (شائعة جداً في الأجهزة القديمة)
**الأعراض:** التاريخ/الساعة في الـ BIOS بيرجعوا غلط أو بيبقى التاريخ بعيد جداً، وإعدادات الـ BIOS (ترتيب الإقلاع وخيارات USB) مش بتتحفظ بعد ما تطفي الجهاز. يعني بطارية العملة (CR2032) خلصت.

**ليه بتأخر إقلاع الـ USB:** في كل تشغيل بارد الـ BIOS بيرجع للإعدادات الافتراضية، فبينطفي خيار **USB Legacy Support / USB Boot** — قائمة F9 لسه بتعرض الفلاشة، بس لما تختارها الجهاز بيرجع للهارد بصمت، وبيطبع "Non-System disk or disk error".

**الحل:**
1. **خدعة الجلسة (جربها حالاً قبل ما تشتري أي حاجة):** والجهاز شغال، ادخل BIOS (F10)، فعّل **USB Legacy Support / USB Boot**، اضغط F10 للحفظ — الجهاز بيعمل إعادة تشغيل بس مش بيقفل خالص. الإعدادات بتفضل محفوظة في إعادة التشغيل الساخنة حتى لو البطارية بايظة. فوراً اضغط **Esc/F9** واختار الفلاشة. لو بدأ تثبيت ويندوز → البطارية كانت المشكلة كلها.
2. **استبدل البطارية (CR2032، حوالي ٢٠–٣٠ جنيه):** افصل الكهرباء، فك البطارية القديمة من اللوحة الأم، ركّب الجديدة (جهة + لفوق). بعدين اضبط ترتيب الإقلاع مرة واحدة — هيتحفظ خلاص، والإقلاع من USB هيشتغل كل مرة.
3. جرب كل أنواع مداخل الـ USB اللي بتظهر في قائمة F9 (مثلاً "USB Hard Drive" مقابل "USB Key") — في بعض الـ BIOS نوع واحد بس هو اللي بيقلع فعلاً.

### هـ. لو إقلاع الـ USB مش شغال خلاص: الحل بـ DVD
- اكتب ملف الـ ISO على **DVD-R** من أي جهاز كمبيوتر فيه كاتب أقراص (صديق، مكتب، أو كافيه إنترنت — ٥ دقايق بس)، بخاصية "Burn disc image" المدمجة في ويندوز أو برنامج ImgBurn.
- قلّع جهاز HP من **مشغل الأقراص الداخلي** (خلي CD/DVD في مقدمة الإقلاع — إقلاع DVD من المشغل الداخلي شغال على الأجهزة القديمة حتى لو إقلاع USB بايظ).
- ملحوظة: مشغل DVD **خارجي USB مش هيجيب نتيجة** — هيقع في نفس مشكلة إقلاع USB. لازم يكون مشغل داخلي IDE/SATA.
