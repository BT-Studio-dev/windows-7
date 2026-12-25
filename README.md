# Windows 7 SP1 Ultimate x64 — ISO, verification & update fix

[![Build win7iso](https://github.com/BT-Studio-dev/windows-7/actions/workflows/rust-build.yml/badge.svg)](https://github.com/BT-Studio-dev/windows-7/actions/workflows/rust-build.yml)
Everything around the ISO **`en_windows_7_ultimate_with_sp1_x64_dvd_u_677332.iso`** — download it, verify it, check your PC is ready, and fix updates after install. PowerShell 2.0+ compatible (runs on a bare Windows 7, no admin needed).

## Files in this repo

| File | What it does |
|------|--------------|
| `Download-Win7ISO.ps1` | Downloads the ISO (fresh os.click link every run), verifies size + SHA-1 + MD5 + SHA-256, prints size in **GB and MB** |
| `Check-System.ps1` | Checks **CPU / RAM / disk / GPU** against the official Windows 7 x64 requirements — PASS/FAIL verdict |
| `Check-Win11.ps1` | Windows 11 eligibility check — **SUPPORTED / NOT SUPPORTED** verdict (TPM 2.0, Secure Boot, CPU generation, RAM, disk) |
| `KB-UPDATE-FIX.md` | The manual **KB list** that makes Windows Update work again, in numbered install order |
| `src/main.rs` + `Cargo.toml` | **Rust tool `win7iso`** — `check` (CPU/RAM/disk), `win11` (TPM/Secure Boot/CPU-list eligibility), `download` (fresh link, resumable), `verify` (size + SHA-1/MD5/SHA-256 in one pass), `kb` (offline KB list) |
| `.github/workflows/rust-build.yml` | Builds `win7iso.exe` **online on GitHub Actions** — a Windows 7-compatible x64 exe |

## The ISO — verified facts

| Fact | Value |
|------|-------|
| File | `en_windows_7_ultimate_with_sp1_x64_dvd_u_677332.iso` |
| Edition | Windows 7 **Ultimate**, **Service Pack 1**, build **7601.17514** |
| Language / Arch | English / **x64 (64-bit)** |
| **Exact size** | **3,320,903,680 bytes** |
| In GB & MB | **3.09 GB** (Windows/Explorer style) = **3,167 MB** — decimal (SI): **3.32 GB** = **3,320.9 MB** |
| SHA-1 | `36AE90DEFBAD9D9539E649B193AE573B77A71C83` |
| MD5 | `C9F7ECB768ACB82DAACF5030E14B271E` |
| SHA-256 | `36F4FA2416D0982697AB106E3A72D2E120DBCDB6CC54FD3906D06120D0653808` |
| Already included | **SP1** + installation hotfix **KB2534111** (the `u` in the filename) — verified May 2011 media refresh |

**"2009 Windows 7"?** The *original* 2009 Windows 7 is build **7600.16385** — a different file. This ISO is the **SP1 media refresh (2011)**: same product, but SP1 is already baked in, so you never install SP1 separately. It's the one everybody should use.

**"3.00 GB"?** No — the real file is **3.09 GB (3,167 MB)**. If a download shows 3.00 GB or another number, it's truncated or wrong; the verifier script will catch it.

## Download

- **OS.click page (free, no keys needed):** https://os.click/en/Windows:Windows_7:7601.17514:Ultimate:en:x64 — every visit hands out a **fresh** `dl.os.click` link (old ones expire; e.g. a link from 2025-12-24 lasted ~1 day). Free forever, nothing to fix.
- **Mirror:** https://archive.org/details/en_windows_7_ultimate_with_sp1_x64_dvd_u_677332_202412 (also https://archive.org/details/win-7-ult-sp-1-english-x-64_202310)
- **Official Microsoft metadata to cross-check:** https://www.heidoc.net/php/myvsdump_details.php?id=P1241F46948Ax64Len

### Quick start

```bat
:: 1. Is this PC ready for Windows 7 x64? (CPU, RAM, disk)
powershell -ExecutionPolicy Bypass -File .\Check-System.ps1

:: 2. Download + verify (grabs a fresh link automatically, ~3.09 GB)
powershell -ExecutionPolicy Bypass -File .\Download-Win7ISO.ps1

:: ...or paste your own fresh link from the os.click page:
powershell -ExecutionPolicy Bypass -File .\Download-Win7ISO.ps1 -Url "https://dl.os.click/....iso?md5=...&expires=..."

:: 3. Verify a file you already downloaded:
powershell -ExecutionPolicy Bypass -File .\Download-Win7ISO.ps1 -VerifyOnly

:: (optional) check Windows 11 eligibility on the same PC
powershell -ExecutionPolicy Bypass -File .\Check-Win11.ps1
```

Verify manually instead (Windows built-in):
```bat
certutil -hashfile en_windows_7_ultimate_with_sp1_x64_dvd_u_677332.iso SHA1
```

## After download

1. **Bootable USB:** [Rufus](https://rufus.ie) → select the ISO → MBR + BIOS (or UEFI-CSM for old PCs) → write. Or the old [Windows USB/DVD Download Tool](https://support.microsoft.com/help/9780).
2. **DVD:** 3.09 GB fits a **single-layer 4.7 GB DVD±R** — just burn the ISO image.
3. **Install** → then follow **`KB-UPDATE-FIX.md`**: KB3020369 → KB3172605 → KB3138612 → KB4490628 → KB4474419 → KB4536952 → **KB4534310** (the final free update).

## Rust tool — win7iso (built online on GitHub)

The PowerShell scripts work everywhere; `win7iso` is the native Rust version: **one small exe (~2–3 MB), no .NET, tiny RAM/CPU use**, and it enforces the real ISO size — **3.09 GB (3,320,903,680 bytes)**. If a download hands you ~300 MB, that is **NOT this ISO** (truncated/fake) and the tool refuses it.

**Get the exe (github online build):** repo → **Actions** → *Build win7iso (Windows 7 x64)* → latest run → artifact **win7iso-win7-x64**. CI builds with the `x86_64-pc-windows-gnu` (mingw) target, so the exe runs on plain **Windows 7 SP1 x64** — no UCRT/.NET prerequisites. (Modern Rust toolchains no longer *run* on Windows 7, which is exactly why the build happens online on GitHub.) The 3.09 GB ISO itself is **never committed** — `.gitignore` blocks `*.iso`, so the repo stays tiny.

**Use it on the Windows 7 PC:**
```bat
win7iso check                              :: CPU / RAM / disk vs Win7 x64 requirements
win7iso win11                              :: Windows 11 eligibility (TPM / Secure Boot / CPU list / RAM / disk)
win7iso download                           :: fresh os.click link + resumable download
win7iso verify                             :: size + SHA-1 + MD5 + SHA-256 (one pass)
win7iso all                                :: download + verify
win7iso kb                                 :: the KB update-fix list, offline reference
win7iso download --url "https://dl.os.click/....iso?md5=...&expires=..."
```

**Running the exe — fixes for the usual errors:**

- **`'win7iso' is not recognized as an internal or external command`** → cmd is not in the exe's folder. The artifact download is a **ZIP** — extract it first, then `cd` into that folder and run it:
  ```bat
  cd C:\Users\you\Downloads\win7iso-win7-x64
  win7iso check
  ```
  (In PowerShell: `\ .\win7iso.exe check`.) Or double-click `win7iso.exe` — since v1.2 it opens a **menu window that stays open** (no flashing cmd).
- **"Windows protected your PC" (SmartScreen)** → the exe is unsigned: click *More info* → *Run anyway*.
- **`win7iso` crashes at startup with 0xc0000005 on Windows 7** → that was **v1.3.0 and earlier** (built with modern Rust; Rust std ≥ 1.78 produces exes that cannot start on Windows 7 — [rust-lang/rust#143268](https://github.com/rust-lang/rust/issues/143268)). **v1.3.1+ is built with Rust 1.77.2 (the last Windows 7-compatible std)** and starts fine. If you still have the old exe, replace it with the latest Actions artifact.
- **Antivirus quarantined it** → unsigned mingw exe, false positive: restore + allow, or build it yourself with cargo.
- **`win7iso` with no arguments** now shows the interactive menu (1 check / 2 win11 / 3 download / 4 verify / 5 all / 6 kb / 0 exit) and waits for Enter after every step — the window never closes by itself.

**Build it yourself** (any PC with Rust + mingw-w64): `cargo build --release --target x86_64-pc-windows-gnu`

## "Missing .dll" errors + WebView2 (v1.3)

**Is a missing-.dll error real?** — `win7iso dll` parses the PE import table of `win7iso.exe` itself (or any program: `win7iso dll -f C:\path\to\prog.exe`), then checks every imported DLL against `System32`/`SysWOW64`:
- all present → verdict **"the error is NOT real for this exe"** (it comes from another program — check that one instead)
- something missing → verdict **"the error is real"**, with the fix printed: `VCRUNTIME140/MSVCP140` → install the **VC++ 2015–2022 Redistributable (x64)**; `WebView2Loader.dll` → the app must ship it next to its exe / install the WebView2 runtime; `D3DCOMPILER_47`/`DWrite` on Win7 → **KB2670838** via Windows Update.

`win7iso.exe` itself imports **only standard Windows DLLs** (kernel32/advapi32/ws2_32/msvcrt/ntdll/bcrypt…) — all present on Windows 7 SP1. It needs **no .NET, no VC++ redist, no WebView2**.

**WebView2 on Windows 7 — the real situation** (Microsoft Edge Blog, Dec 2022):
- **Runtime 109 is the last version that supports Windows 7/8.1** — no 110+ ever will.
- Installing the **Evergreen Bootstrapper** on Win7 today installs **109 by design** (that's the built-in "fix" — Microsoft made post-EOL installs fall back to 109).
- **Fixed Version packages above 109 fail to start** on Windows 7 — don't chase newer ones.
- No features/security updates after **Oct 10, 2023**; the final updated build is **109.0.1518.140** (Sep 2023) — grab it from the [Update Catalog](https://www.catalog.update.microsoft.com/Search.aspx?q=webview2%20Runtime%20version%20109) (x64, ~143 MB) or via the [bootstrapper](https://developer.microsoft.com/en-us/microsoft-edge/webview2).
- `win7iso webview2` detects the installed runtime (HKLM/HKCU EdgeUpdate registry, per Microsoft's official detection method) and prints exactly this verdict for your machine.

## Windows 11 instead?

`Check-Win11.ps1` gives the **SUPPORTED / NOT SUPPORTED** verdict for Windows 11 on the same PC: TPM 2.0, UEFI + Secure Boot capable, 2+ core 64-bit CPU on Microsoft's supported list (best-effort offline check), 4 GB RAM, 64 GB storage, DirectX 12 / WDDM 2.0 GPU. Both check scripts run on Windows 7 *and* copy cleanly to Windows 10/11 (PowerShell 2.0 through 7).

- Most Windows-7-era PCs get **NOT SUPPORTED** (no TPM 2.0, pre-8th-gen Intel / pre-Ryzen CPUs). For those, stick with Windows 7 — follow the KB fix above. (Windows 10 itself left support on 2025-10-14.)
- If it says **SUPPORTED** or **POSSIBLY SUPPORTED**, confirm with Microsoft's official [PC Health Check app](https://aka.ms/PCHealthCheck), then upgrade from the [Windows 11 download page](https://www.microsoft.com/software-download/windows11).
- Windows 11 24H2+ additionally requires CPUs with SSE4.2/POPCNT — all officially supported CPUs have them.

## Keys — the honest note

There are **no free keys** and no infinite-activation fixes here, and there won't be. Windows 7 needs a genuine license (an old retail/OEM sticker key from a retired PC still activates fine online). Everything else — download, verify, install, update fix — is fully covered above.
