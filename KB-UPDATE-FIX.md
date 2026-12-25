# KB-UPDATE-FIX — Windows 7 SP1 x64 update fix (manual KB list)

The goal: a freshly installed **en_windows_7_ultimate_with_sp1_x64_dvd_u_677332.iso** (SP1, build 7601.17514) gets Windows Update working again in 2025+, then reaches the **final** Windows 7 updates. All listed for **x64** — the ISO in this repo is 64-bit.

Why it's broken: Microsoft ended support **2020-01-14**, and since **July 2019** every new update is **SHA-2 signed** — a plain SP1 install can't even verify them, and "Checking for updates…" hangs forever. Installing ~7 KBs by hand fixes all of it.

> **Already inside your ISO:** KB2534111 (the installation hotfix — that's the "u" in `dvd_u_677332`). No action needed.

## Install order (numbered — do them top to bottom)

### Stage 1 — make Windows Update work again (no internet updates needed, install from files)

| # | KB | What it is | Download |
|---|-----|------------|----------|
| 1 | **KB3020369** | April 2015 **Servicing Stack Update** — prerequisite for everything below | [Catalog](https://www.catalog.update.microsoft.com/Search.aspx?q=KB3020369) · [Info](https://support.microsoft.com/help/3020369) |
| 2 | **KB3172605** | July 2016 **update rollup** — bundles 2015–2016 fixes incl. a newer servicing stack | [Catalog](https://www.catalog.update.microsoft.com/Search.aspx?q=KB3172605) · [Info](https://support.microsoft.com/help/3172605) |
| 3 | **KB3138612** | March 2016 **Windows Update client** — fixes the endless "Checking for updates…" hang | [Catalog](https://www.catalog.update.microsoft.com/Search.aspx?q=KB3138612) · [Info](https://support.microsoft.com/help/3138612) |

⚡ Optional shortcut: **KB3125574** (April 2016 *Convenience Rollup*, ~500 MB) can replace KB3172605 — it bundles *all* post-SP1 fixes up to April 2016. Install it **after** KB3020369, before KB3138612. It installs slowly (~30–60 min, looks frozen — it isn't).

**→ REBOOT**

### Stage 2 — SHA-2 support (mandatory: post-July-2019 updates only install with it)

| # | KB | What it is | Download |
|---|-----|------------|----------|
| 4 | **KB4490628** | March 2019 **Servicing Stack Update** — prerequisite | [Catalog](https://www.catalog.update.microsoft.com/Search.aspx?q=KB4490628) · [Info](https://support.microsoft.com/help/4490628) |
| 5 | **KB4474419** | **SHA-2 code signing support** (Sept 2018) | [Catalog](https://www.catalog.update.microsoft.com/Search.aspx?q=KB4474419) · [Info](https://support.microsoft.com/help/4474419) |

**→ REBOOT**

### Stage 3 — the final updates (last free ones, install manually or via Windows Update)

| # | KB | What it is | Download |
|---|-----|------------|----------|
| 6 | **KB4536952** | January 2020 **Servicing Stack Update** | [Catalog](https://www.catalog.update.microsoft.com/Search.aspx?q=KB4536952) · [Info](https://support.microsoft.com/help/4536952) |
| 7 | **KB4534310** | **January 2020 Monthly Rollup — the FINAL free Windows 7 update** (2020-01-14) | [Catalog](https://www.catalog.update.microsoft.com/Search.aspx?q=KB4534310) · [Info](https://support.microsoft.com/help/4534310) |

**→ REBOOT. Done.** This is the true end of the line for free updates.

Alternatives / extras for Stage 3:
- **KB4534314** — January 2020 *Security-Only* update (smaller, if you don't want the full rollup).
- **KB4539602** — small follow-up fixing a Bitdefender glitch in KB4534310 (optional).
- **KB4535102** — January 2020 .NET Framework 3.5.1–4.8 security rollup (optional, do last).
- ESU (paid) customers only: activate with **KB4522133**, final ESU rollup is **KB5022338** (Jan 10, 2023). Not needed for home machines.

### Optional quality-of-life (not security)
- **.NET Framework 4.8** for Win7 SP1 — packaged as **KB4503548**: [Catalog](https://www.catalog.update.microsoft.com/Search.aspx?q=KB4503548)
- **IE11** (optional, most people skip it) — needs a few prerequisites; Microsoft's [IE11 installer page](https://support.microsoft.com/help/18520) picks the right files.

## How to install an .msu

Pick the **x64** package in the catalog, download the `Windows6.1-KBxxxxxxx-x64.msu`, then either:

- **Double-click** it, wait, reboot when it says so, **or**
- Run quietly from a command prompt (run as Administrator):
  ```bat
  wusa.exe "C:\updates\Windows6.1-KB3020369-x64.msu" /quiet /norestart
  ```

`/norestart` + one manual reboot between stages is easier than letting each one reboot your PC.

**Downloading on a modern PC and copying over:** the standard offline method. The Microsoft Update Catalog works fine on Windows 10/11 — download all the `.msu` files there (any browser), put them on a USB stick, copy them to the Windows 7 machine, and install with `wusa.exe` or a double-click. The Windows 7 box needs no internet until the final Windows Update pass.

**Check what's installed** after each stage:
```bat
wmic qfe get HotFixID,InstalledOn
```

## Notes

- First run of Windows Update after Stage 1 can scan **1–2 hours**. That's normal — the client rebuilds its index. Let it sit.
- If Windows Update still misbehaves, run its troubleshooter or check that the **BITS** and **Windows Update** services are started (`services.msc`).
- Everything on this list is Microsoft's own software, from Microsoft's own Catalog. **No activation keys, cracks or bypasses belong here** — use a genuine license.
