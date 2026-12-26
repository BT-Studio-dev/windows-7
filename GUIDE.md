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
