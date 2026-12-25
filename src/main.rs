// win7iso - Windows 7 SP1 Ultimate x64 ISO tool.
//
// Commands:
//   check     CPU / RAM / disk check against the Windows 7 x64 requirements
//   download  fetch a FRESH link from os.click (their links expire) + download (resumable)
//   verify    exact size (3,320,903,680 bytes = 3.09 GB / 3,167 MB) + SHA-1 + MD5 + SHA-256
//   all       download + verify
//
// Design goals: single small exe, no .NET, tiny RAM/CPU use, runs on plain Windows 7 SP1 x64
// (built with the x86_64-pc-windows-gnu target so it links against msvcrt, not UCRT).
// The ISO itself is NEVER committed to the repo (.gitignore blocks *.iso).

use std::env;
use std::fs::{File, OpenOptions};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::process::exit;
use std::time::{Duration, Instant};

use md5::Md5;
use sha2::{Digest, Sha256};
use sha1::Sha1;
use ureq::Agent;

const ISO_NAME: &str = "en_windows_7_ultimate_with_sp1_x64_dvd_u_677332.iso";
const ISO_SIZE: u64 = 3_320_903_680; // exact: 3.09 GB (Explorer) = 3,167 MB; decimal 3.32 GB / 3,320.9 MB
const SHA1_EXP: &str = "36AE90DEFBAD9D9539E649B193AE573B77A71C83";
const MD5_EXP: &str = "C9F7ECB768ACB82DAACF5030E14B271E";
const SHA256_EXP: &str = "36F4FA2416D0982697AB106E3A72D2E120DBCDB6CC54FD3906D06120D0653808";
const PAGE_URL: &str = "https://os.click/en/Windows:Windows_7:7601.17514:Ultimate:en:x64";

// ---------------------------------------------------------------------------
// helpers
// ---------------------------------------------------------------------------
fn gib(b: u64) -> f64 {
    b as f64 / (1024.0 * 1024.0 * 1024.0)
}

fn mib(b: u64) -> f64 {
    b as f64 / (1024.0 * 1024.0)
}

fn print_sizes(label: &str, b: u64) {
    println!("  {} size:", label);
    println!("    bytes  : {}", b);
    println!("    GB     : {:.2} GB  (Windows/Explorer style, 1024-based)", gib(b));
    println!("    MB     : {} MB  (Windows style, 1024-based)", mib(b).round() as u64);
    println!("    GB(SI) : {:.2} GB  (decimal, 1000-based)", b as f64 / 1_000_000_000.0);
    println!("    MB(SI) : {:.1} MB  (decimal, 1000-based)", b as f64 / 1_000_000.0);
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

fn make_agent() -> Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(30))
        .user_agent("win7iso/1.0 (Windows 7 ISO downloader/verifier)")
        .build()
}

struct Opts {
    url: String,
    outdir: PathBuf,
    file: Option<PathBuf>,
}

fn parse_opts(a: &[String]) -> Opts {
    let mut o = Opts {
        url: String::new(),
        outdir: PathBuf::from("."),
        file: None,
    };
    let mut i = 0;
    while i < a.len() {
        match a[i].as_str() {
            "--url" => {
                i += 1;
                if i < a.len() {
                    o.url = a[i].clone();
                }
            }
            "-o" | "--out" => {
                i += 1;
                if i < a.len() {
                    o.outdir = PathBuf::from(&a[i]);
                }
            }
            "-f" | "--file" => {
                i += 1;
                if i < a.len() {
                    o.file = Some(PathBuf::from(&a[i]));
                }
            }
            _ => {}
        }
        i += 1;
    }
    o
}

fn usage() {
    println!("win7iso 1.3 - Windows 7 SP1 Ultimate x64 ISO tool (runs on Windows 7, low CPU/RAM)");
    println!("");
    println!("  win7iso check              CPU / RAM / disk check for Windows 7 x64");
    println!("  win7iso win11              Windows 11 eligibility check (TPM / Secure Boot / CPU list / RAM / disk)");
    println!("  win7iso dll                check DLL dependencies of this exe (or -f OTHER.exe) - real missing-.dll check");
    println!("  win7iso webview2           detect the installed WebView2 runtime + Windows 7 install/update info");
    println!("  win7iso download           fresh os.click link + download the 3.09 GB ISO (resumable)");
    println!("  win7iso verify             size (3,320,903,680 bytes) + SHA-1 + MD5 + SHA-256");
    println!("  win7iso all                download + verify");
    println!("  win7iso kb                 the KB update-fix list (offline reference)");
    println!("");
    println!("  options: --url LINK    use this download link (from the os.click page)");
    println!("           -o DIR        download folder (default: current folder)");
    println!("           -f FILE       file to verify (default: the ISO in the current folder)");
    println!("");
    println!("  tip: run it from the folder that contains win7iso.exe:");
    println!("         cd C:\\Users\\you\\Downloads\\win7iso-win7-x64   then   win7iso check");
    println!("  (double-clicking win7iso.exe opens a menu instead - the window stays open)");
}

// ---------------------------------------------------------------------------
// interactive menu: shown when the exe is double-clicked (no args + a console).
// the window STAYS OPEN - after every action it waits for Enter.
// ---------------------------------------------------------------------------
fn wait_enter() {
    let mut s = String::new();
    println!();
    println!("Press Enter to return to the menu...");
    let _ = std::io::stdin().read_line(&mut s);
}

fn interactive(agent: &Agent) -> i32 {
    let mut last_code = 0;
    loop {
        println!("");
        println!("=====================================================");
        println!("  win7iso 1.3 - Windows 7 SP1 Ultimate x64 ISO tool");
        println!("=====================================================");
        println!("  1) Check this PC for Windows 7 x64   (CPU / RAM / disk)");
        println!("  2) Check Windows 11 eligibility      (TPM / Secure Boot / CPU)");
        println!("  3) Check DLL dependencies            (is a 'missing .dll' error real?)");
        println!("  4) WebView2 runtime check            (Win7 install / update info)");
        println!("  5) Download the ISO                  (fresh link, 3.09 GB, resumable)");
        println!("  6) Verify the ISO                    (size + SHA-1 / MD5 / SHA-256)");
        println!("  7) Download + verify");
        println!("  8) Show the KB update-fix list");
        println!("  9) Command line help");
        println!("  0) Exit");
        print!("Choice: ");
        let _ = std::io::Write::flush(&mut std::io::stdout());

        let mut ch = String::new();
        if std::io::stdin().read_line(&mut ch).is_err() {
            return last_code;
        }
        match ch.trim() {
            "1" => last_code = cmd_check(),
            "2" => last_code = cmd_win11(),
            "3" => last_code = cmd_dll(&[]),
            "4" => last_code = cmd_webview2(&[]),
            "5" => last_code = cmd_download(agent, &[]),
            "6" => last_code = cmd_verify(&[]),
            "7" => last_code = cmd_all(agent, &[]),
            "8" => last_code = cmd_kb(),
            "9" => {
                usage();
                last_code = 0;
            }
            "0" | "q" | "exit" => return last_code,
            "" => {}
            other => {
                println!("Unknown choice: {}", other);
                last_code = 0;
            }
        }
        wait_enter();
    }
}

// ---------------------------------------------------------------------------
// Windows 11 supported-CPU list (offline best-effort, matches Check-Win11.ps1 logic)
// Returns "yes" / "no" / "unsure".
// ---------------------------------------------------------------------------
fn norm_name(raw: &str) -> String {
    let n = raw.to_lowercase();
    let n = n
        .replace("(r)", "")
        .replace("(tm)", "")
        .replace("(c)", "");
    n.split_whitespace().collect::<Vec<&str>>().join(" ")
}

fn cpu_supported(raw: &str) -> &'static str {
    let n = norm_name(raw);

    if n.contains("core ultra") {
        return "yes";
    }

    // Intel Core i3/i5/i7/i9: 8th gen+ supported (rare exception: i7-7820HQ)
    if n.contains("core i3") || n.contains("core i5") || n.contains("core i7") || n.contains("core i9") {
        if n.contains("7820hq") {
            return "yes";
        }
        let b = n.as_bytes();
        for i in 0..b.len() {
            if b[i] == b'i'
                && i + 1 < b.len()
                && (b[i + 1] == b'3' || b[i + 1] == b'5' || b[i + 1] == b'7' || b[i + 1] == b'9')
            {
                let mut j = i + 2;
                while j < b.len() && (b[j] == b'-' || b[j] == b' ') {
                    j += 1;
                }
                let mut digits = String::new();
                while j < b.len() && b[j].is_ascii_digit() {
                    digits.push(b[j] as char);
                    j += 1;
                }
                if digits.len() == 5 && digits.starts_with('1') {
                    return "yes";
                } // 10xxx-14xxx
                if digits.len() == 4 && (digits.starts_with('8') || digits.starts_with('9')) {
                    return "yes";
                } // 8xxx/9xxx
                return "no";
            }
        }
        return "no";
    }

    // Intel Xeon
    if n.contains("xeon") {
        if n.contains("gold") || n.contains("platinum") || n.contains("silver") || n.contains("bronze") {
            return "yes";
        }
        if n.contains("e-2") || n.contains("e-3") || n.contains("e-9") {
            return "yes";
        } // Scalable E-2xxx etc.
        if n.contains("e3-") {
            return if n.contains(" v5") || n.contains(" v6") {
                "yes"
            } else if n.contains(" v2") || n.contains(" v3") || n.contains(" v4") {
                "unsure"
            } else {
                "no"
            };
        }
        if n.contains("e5-") || n.contains("e7-") {
            return if [" v2", " v3", " v4", " v5", " v6"]
                .iter()
                .any(|s| n.contains(s))
            {
                "yes"
            } else {
                "no"
            };
        }
        return "unsure";
    }

    if n.contains("celeron") {
        return if n.contains("n4") || n.contains("j4") {
            "yes"
        } else {
            "no"
        };
    }

    if n.contains("pentium") {
        if n.contains("silver n5") || n.contains("silver j5") {
            return "yes";
        }
        if n.contains("gold g5") || n.contains("gold g6") || n.contains("gold g7") {
            return "yes";
        }
        if ["4410", "4415", "5405", "5406", "6405", "6500"]
            .iter()
            .any(|s| n.contains(s))
        {
            return "yes";
        }
        return "no";
    }

    for m in ["n100", "n150", "n200", "n250", "n305", "n95", "n97"] {
        if n.contains(m) {
            return "yes";
        }
    }

    if n.contains("atom") {
        return if n.contains("x7-e39") || n.contains("x7 e39") {
            "yes"
        } else {
            "no"
        };
    }

    if n.contains("ryzen") || n.contains("threadripper") || n.contains("epyc") {
        return "yes";
    }

    if n.contains("athlon") {
        return if n.contains("gold 3") || n.contains("silver 3") {
            "yes"
        } else {
            "no"
        };
    }

    for legacy in ["core2", "core 2", "pentium d", "celeron m", "turion", "fx-", "a4-", "a6-", "a8-", "a10-", "a12-"] {
        if n.contains(legacy) {
            return "no";
        }
    }

    "unsure"
}

// ---------------------------------------------------------------------------
// fresh link from the os.click page (their links expire -> fetch one every run)
// ---------------------------------------------------------------------------
fn fresh_link(agent: &Agent) -> Result<String, String> {
    println!("Fetching a fresh link from: {}", PAGE_URL);
    let resp = agent
        .get(PAGE_URL)
        .call()
        .map_err(|e| format!("could not reach os.click: {}", e))?;
    let html = resp
        .into_string()
        .map_err(|e| format!("could not read the page: {}", e))?;

    let marker = "https://dl.os.click/";
    let mut from = 0usize;
    while let Some(pos) = html[from..].find(marker) {
        let abs = from + pos;
        let rest = &html[abs..];
        let end = rest.find('"').ok_or("malformed link on the page")?;
        let link = &rest[..end];
        if link.contains(ISO_NAME) && link.contains(".iso?") {
            return Ok(link.to_string());
        }
        from = abs + 1;
    }
    Err(format!(
        "no download link for {} on the page. Open {} in a browser, copy the ISO link and use: win7iso download --url \"LINK\"",
        ISO_NAME, PAGE_URL
    ))
}

// ---------------------------------------------------------------------------
// download (streams to disk, tiny RAM use, supports resume)
// ---------------------------------------------------------------------------
fn download(agent: &Agent, url: &str, out: &Path) -> Result<(), String> {
    println!("Target : {}", out.display());
    print_sizes("expected", ISO_SIZE);

    let mut have: u64 = 0;
    if out.exists() {
        have = std::fs::metadata(out).map_err(|e| e.to_string())?.len();
    }
    if have >= ISO_SIZE {
        println!("File already present at full size - skipping download (run  win7iso verify ).");
        return Ok(());
    }

    let resp;
    let mut appending = false;
    if have > 0 {
        println!("Found {} MB from an interrupted download - trying to resume...", mib(have) as u64);
        match agent.get(url).set("Range", &format!("bytes={}-", have)).call() {
            Ok(r) if r.status() == 206 => {
                appending = true;
                resp = r;
            }
            Ok(_) => {
                println!("Server does not support resume - starting over.");
                resp = agent.get(url).call().map_err(|e| e.to_string())?;
            }
            Err(_) => {
                println!("Resume not possible - starting over.");
                resp = agent.get(url).call().map_err(|e| e.to_string())?;
            }
        }
    } else {
        resp = agent.get(url).call().map_err(|e| e.to_string())?;
    }

    if let Some(cl) = resp.header("Content-Length").and_then(|v| v.parse::<u64>().ok()) {
        let expect_total = if appending { have + cl } else { cl };
        if expect_total != ISO_SIZE {
            println!("WARNING: server says this download is {} bytes,", expect_total);
            println!("         but the genuine ISO is {} bytes (3.09 GB / 3,167 MB).", ISO_SIZE);
            println!("         A ~300 MB file is NOT this ISO. Check the link.");
        }
    }

    let file = if appending {
        OpenOptions::new().append(true).open(out).map_err(|e| e.to_string())?
    } else {
        File::create(out).map_err(|e| e.to_string())?
    };

    let mut reader = resp.into_reader();
    let mut w = BufWriter::with_capacity(1 << 20, file);
    let mut buf = vec![0u8; 256 * 1024];
    let mut total: u64 = if appending { have } else { 0 };
    let started = Instant::now();
    let mut last = Instant::now();

    loop {
        let n = reader.read(&mut buf).map_err(|e| format!("read error: {}", e))?;
        if n == 0 {
            break;
        }
        w.write_all(&buf[..n]).map_err(|e| format!("write error: {}", e))?;
        total += n as u64;
        if last.elapsed() >= Duration::from_secs(5) {
            last = Instant::now();
            let pct = (total as f64 * 100.0 / ISO_SIZE as f64).min(100.0);
            println!(
                "  {:.2} GB / 3.09 GB ({:.0}%)  [{} MB done]",
                gib(total),
                pct,
                mib(total) as u64
            );
        }
    }
    w.flush().map_err(|e| e.to_string())?;
    drop(w);

    println!(
        "Download finished: {} bytes in {}s ({:.2} GB)",
        total,
        started.elapsed().as_secs(),
        gib(total)
    );
    if total != ISO_SIZE {
        println!("[FAIL] size mismatch: got {} bytes, expected {} bytes (3.09 GB).", total, ISO_SIZE);
        println!("       The file is incomplete - re-run  win7iso download  to resume, or delete it and retry.");
        print_sizes("got", total);
        return Err("size mismatch".into());
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// verify: size gate + all three hashes in ONE pass (low CPU/RAM)
// ---------------------------------------------------------------------------
fn verify(out: &Path) -> Result<(), String> {
    if !out.exists() {
        return Err(format!("file not found: {}", out.display()));
    }
    let len = std::fs::metadata(out).map_err(|e| e.to_string())?.len();
    println!("File   : {}", out.display());
    print_sizes("actual", len);

    if len != ISO_SIZE {
        println!("");
        println!("[FAIL] Wrong size. The genuine ISO is exactly {} bytes (3.09 GB / 3,167 MB).", ISO_SIZE);
        println!("       A ~300 MB file is NOT this ISO - it is truncated or a different file.");
        return Err("wrong size".into());
    }

    println!("Hashing 3.09 GB in one pass (low RAM, ~1 MB buffers)...");
    let f = File::open(out).map_err(|e| e.to_string())?;
    let mut r = BufReader::with_capacity(1 << 20, f);
    let mut h1 = Sha1::new();
    let mut hm = Md5::new();
    let mut h2 = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    let mut done: u64 = 0;
    let mut last = Instant::now();

    loop {
        let n = r.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        h1.update(&buf[..n]);
        hm.update(&buf[..n]);
        h2.update(&buf[..n]);
        done += n as u64;
        if last.elapsed() >= Duration::from_secs(10) {
            last = Instant::now();
            println!("  {:.2} GB hashed...", gib(done));
        }
    }

    let got1 = hex(&h1.finalize());
    let gotm = hex(&hm.finalize());
    let got2 = hex(&h2.finalize());

    println!("  SHA-1   expected: {}", SHA1_EXP);
    println!("  SHA-1   actual  : {}", got1.to_uppercase());
    println!("  MD5     expected: {}", MD5_EXP);
    println!("  MD5     actual  : {}", gotm.to_uppercase());
    println!("  SHA-256 expected: {}", SHA256_EXP);
    println!("  SHA-256 actual  : {}", got2.to_uppercase());

    if got1.eq_ignore_ascii_case(SHA1_EXP)
        && gotm.eq_ignore_ascii_case(MD5_EXP)
        && got2.eq_ignore_ascii_case(SHA256_EXP)
    {
        println!("[OK] all hashes match - genuine Microsoft ISO, ready for USB/DVD.");
        Ok(())
    } else {
        Err("hash mismatch - DO NOT USE this file. Delete it and download again.".into())
    }
}

// ---------------------------------------------------------------------------
// system check (WinAPI, no WMI, no deps at runtime)
// ---------------------------------------------------------------------------
#[cfg(windows)]
mod sysinfo {
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    use windows_sys::Win32::System::SystemInformation::{
        GetNativeSystemInfo, GlobalMemoryStatusEx, MEMORYSTATUSEX, SYSTEM_INFO,
    };

    pub struct Info {
        pub cpu: String,
        pub long_mode: bool,
        pub logical: u32,
        pub ram: u64,
        pub c_total: u64,
        pub c_free: u64,
    }

    pub fn gather() -> Info {
        let mut cpu = String::from("unknown");
        let mut long_mode = false;

        // CPU brand string straight from CPUID (std, no external crates)
        #[cfg(target_arch = "x86_64")]
        unsafe {
            use std::arch::x86_64::__cpuid;
            let max = __cpuid(0x8000_0000);
            if max.eax >= 0x8000_0004 {
                let mut bytes = [0u8; 48];
                for (i, leaf) in [0x8000_0002u32, 0x8000_0003, 0x8000_0004].iter().enumerate() {
                    let c = __cpuid(*leaf);
                    let regs = [c.eax, c.ebx, c.ecx, c.edx];
                    for (j, v) in regs.iter().enumerate() {
                        let off = i * 16 + j * 4;
                        bytes[off] = *v as u8;
                        bytes[off + 1] = (*v >> 8) as u8;
                        bytes[off + 2] = (*v >> 16) as u8;
                        bytes[off + 3] = (*v >> 24) as u8;
                    }
                }
                let end = bytes.iter().position(|&b| b == 0).unwrap_or(48);
                let name = String::from_utf8_lossy(&bytes[..end]).trim().to_string();
                if !name.is_empty() {
                    cpu = name;
                }
            }
            // long mode (x64 capable) = CPUID leaf 0x80000001, EDX bit 29
            let ext = __cpuid(0x8000_0001);
            long_mode = (ext.edx & (1u32 << 29)) != 0;
        }

        let mut si: SYSTEM_INFO = unsafe { std::mem::zeroed() };
        unsafe { GetNativeSystemInfo(&mut si) };
        let logical = si.dwNumberOfProcessors;

        let mut ms: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        ms.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        unsafe { GlobalMemoryStatusEx(&mut ms) };
        let ram = ms.ullTotalPhys;

        let mut c_total: u64 = 0;
        let mut c_free: u64 = 0;
        let mut path: Vec<u16> = "C:\\".encode_utf16().collect();
        path.push(0);
        unsafe {
            GetDiskFreeSpaceExW(path.as_ptr(), std::ptr::null_mut(), &mut c_total, &mut c_free);
        }

        Info {
            cpu,
            long_mode,
            logical,
            ram,
            c_total,
            c_free,
        }
    }
}

#[cfg(not(windows))]
mod sysinfo {
    pub struct Info {
        pub cpu: String,
        pub long_mode: bool,
        pub logical: u32,
        pub ram: u64,
        pub c_total: u64,
        pub c_free: u64,
    }

    pub fn gather() -> Info {
        Info {
            cpu: "unknown (non-Windows build)".into(),
            long_mode: cfg!(target_arch = "x86_64"),
            logical: 0,
            ram: 0,
            c_total: 0,
            c_free: 0,
        }
    }
}

// ---------------------------------------------------------------------------
// Windows 11 extras: UEFI / Secure Boot / TPM detection (registry + device, no WMI)
// ---------------------------------------------------------------------------
#[cfg(windows)]
mod win11check {
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::CreateFileW;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_LOCAL_MACHINE,
    };

    const KEY_READ: u32 = 0x2_0019;
    const REG_DWORD: u32 = 4;
    const OPEN_EXISTING: u32 = 3;
    use windows_sys::Win32::System::Registry::HKEY_CURRENT_USER;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    pub fn reg_u32(subkey: &str, value: &str) -> Option<u32> {
        unsafe {
            let mut hkey: HKEY = std::ptr::null_mut();
            let sk = wide(subkey);
            if RegOpenKeyExW(HKEY_LOCAL_MACHINE, sk.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
                return None;
            }
            let vn = wide(value);
            let mut vtype: u32 = 0;
            let mut data: u32 = 0;
            let mut cb: u32 = 4;
            let rc = RegQueryValueExW(
                hkey,
                vn.as_ptr(),
                std::ptr::null_mut(),
                &mut vtype,
                (&mut data) as *mut u32 as *mut u8,
                &mut cb,
            );
            RegCloseKey(hkey);
            if rc != 0 || vtype != REG_DWORD || cb != 4 {
                return None;
            }
            Some(data)
        }
    }

    fn reg_string_with(root: HKEY, subkey: &str, value: &str) -> Option<String> {
        unsafe {
            let mut hkey: HKEY = std::ptr::null_mut();
            let sk = wide(subkey);
            if RegOpenKeyExW(root, sk.as_ptr(), 0, KEY_READ, &mut hkey) != 0 {
                return None;
            }
            let vn = wide(value);
            let mut vtype: u32 = 0;
            let mut buf = [0u8; 512];
            let mut cb: u32 = buf.len() as u32;
            let rc = RegQueryValueExW(
                hkey,
                vn.as_ptr(),
                std::ptr::null_mut(),
                &mut vtype,
                buf.as_mut_ptr(),
                &mut cb,
            );
            RegCloseKey(hkey);
            if rc != 0 || (vtype != 1 && vtype != 2) {
                return None;
            }
            let mut units: Vec<u16> = Vec::new();
            let n = (cb as usize) / 2;
            for i in 0..n.min(256) {
                let lo = buf[i * 2] as u16;
                let hi = (buf[i * 2 + 1] as u16) << 8;
                let c = lo | hi;
                if c == 0 {
                    break;
                }
                units.push(c);
            }
            Some(String::from_utf16_lossy(&units))
        }
    }

    pub fn reg_string_hklm(subkey: &str, value: &str) -> Option<String> {
        reg_string_with(HKEY_LOCAL_MACHINE, subkey, value)
    }

    pub fn reg_string_hkcu(subkey: &str, value: &str) -> Option<String> {
        reg_string_with(HKEY_CURRENT_USER, subkey, value)
    }

    /// Some(true) = TPM device exists, Some(false) = no TPM device, None = unknown.
    pub fn tpm_device_present() -> Option<bool> {
        unsafe {
            let path = wide("\\\\.\\TPM");
            let h = CreateFileW(
                path.as_ptr(),
                0,
                0x1 | 0x2, // share read+write
                std::ptr::null(),
                OPEN_EXISTING,
                0,
                std::ptr::null_mut(),
            );
            if h != INVALID_HANDLE_VALUE {
                CloseHandle(h);
                return Some(true);
            }
            match GetLastError() {
                5 => Some(true),      // access denied -> device exists
                2 | 3 => Some(false), // file/path not found
                _ => None,
            }
        }
    }

    /// TPM SpecVersion via built-in PowerShell (WMI Win32_Tpm), e.g. "2.0, 0, 1.38".
    pub fn tpm_spec_via_powershell() -> Option<String> {
        let out = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "(Get-WmiObject -Namespace 'root/cimv2/security/microsofttpm' -Class Win32_Tpm -ErrorAction SilentlyContinue).SpecVersion",
            ])
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if s.is_empty() {
            None
        } else {
            Some(s)
        }
    }
}

fn cmd_check() -> i32 {
    println!("--- CPU / RAM / disk check for Windows 7 SP1 x64 ---");
    let info = sysinfo::gather();
    println!("CPU model    : {}", info.cpu);
    println!(
        "CPU x64      : {}",
        if info.long_mode {
            "yes (x64 capable)"
        } else {
            "NO -> use the x86 (32-bit) ISO instead"
        }
    );
    println!("Logical CPUs : {}", info.logical);
    println!("RAM          : {:.2} GB ({} bytes)", gib(info.ram), info.ram);
    println!("Disk C:      : {:.2} GB free of {:.2} GB", gib(info.c_free), gib(info.c_total));
    println!("");

    let mut ok = true;
    if !info.long_mode {
        println!("[FAIL] CPU is not x64-capable.");
        ok = false;
    } else {
        println!("[OK] CPU is x64-capable.");
    }
    if info.ram >= 2 * 1024 * 1024 * 1024 {
        println!("[OK] RAM meets the 2 GB minimum for x64 (4 GB+ recommended).");
    } else if info.ram >= 1_862_000_000 {
        // ~1.73 GiB+: a 2 GB stick with a slice reserved for on-board graphics
        println!("[TIGHT] RAM: {:.2} GB visible = a 2 GB stick minus graphics reserve.", gib(info.ram));
        println!("        x64 will install but is tight; the 32-bit (x86) ISO runs snappier here,");
        println!("        or add RAM (DDR2 - cheap for this Core 2 Duo era).");
    } else {
        println!("[FAIL] RAM below the 2 GB minimum for x64 (x86 ISO needs 1 GB).");
        ok = false;
    }
    if info.c_free < 20 * 1024 * 1024 * 1024 {
        println!("[FAIL] C: has less than the 20 GB free needed for an x64 IN-PLACE upgrade.");
        println!("        Free space first:  cleanmgr (Clean up system files), uninstall unused");
        println!("        programs, move big folders to another drive, 'powercfg -h off' (admin");
        println!("        cmd) deletes hiberfil.sys and frees about the size of your RAM.");
        println!("        PLANNING A CLEAN INSTALL? This matters less: setup formats C: anyway -");
        println!("        what counts is the partition size ({:.2} GB total: {}), and you lose", gib(info.c_total),
            if info.c_total >= 20 * 1024 * 1024 * 1024 { "OK" } else { "too small" });
        println!("        everything on C: - back it up first.");
        ok = false;
    } else {
        println!("[OK] C: has the 20+ GB free needed for x64.");
    }

    println!("");
    if ok {
        println!("VERDICT: READY for Windows 7 SP1 x64.");
        0
    } else {
        println!("VERDICT: NOT READY - see the FAIL lines above.");
        1
    }
}

fn cmd_win11() -> i32 {
    #[cfg(windows)]
    let code = win11_run();
    #[cfg(not(windows))]
    let code = {
        println!("The win11 check is Windows-only.");
        2
    };
    code
}

#[cfg(windows)]
fn win11_run() -> i32 {
    use win11check::{reg_u32, tpm_device_present, tpm_spec_via_powershell};

    println!("--- Windows 11 eligibility check (Supported?) ---");
    let info = sysinfo::gather();
    println!("CPU model    : {}", info.cpu);
    println!("Logical CPUs : {}", info.logical);
    println!("RAM          : {:.2} GB", gib(info.ram));
    println!("Disk C:      : {:.2} GB total", gib(info.c_total));
    println!("");

    let mut failed: Vec<String> = Vec::new();
    let mut unsure: Vec<String> = Vec::new();

    if !info.cpu.is_empty() && info.cpu != "unknown" {
        match cpu_supported(&info.cpu) {
            "yes" => println!("[OK] CPU is on the Windows 11 supported list (offline best-effort check)"),
            "no" => {
                println!("[FAIL] CPU is NOT on the Windows 11 supported list (need Intel 8th-gen+ / Ryzen 1000+ / newer)");
                failed.push("CPU not on Microsoft's Windows 11 supported list".into());
            }
            _ => {
                println!("[CHECK] CPU model not recognized - verify with PC Health Check");
                unsure.push("CPU model not recognized by the offline list".into());
            }
        }
        if !info.long_mode {
            println!("[FAIL] CPU is not x64-capable");
            failed.push("CPU is not 64-bit".into());
        }
        if info.logical < 2 {
            println!("[FAIL] fewer than 2 logical cores");
            failed.push("CPU has fewer than 2 logical cores".into());
        }
    } else {
        println!("[CHECK] CPU could not be read");
        unsure.push("CPU could not be read".into());
    }

    if info.ram >= 4 * 1024 * 1024 * 1024 {
        println!("[OK] RAM meets the 4 GB minimum");
    } else if info.ram > 0 {
        println!("[FAIL] RAM below the 4 GB minimum");
        failed.push("RAM below 4 GB".into());
    } else {
        println!("[CHECK] RAM could not be read");
        unsure.push("RAM could not be read".into());
    }

    if info.c_total >= 64 * 1024 * 1024 * 1024 {
        println!("[OK] system drive meets the 64 GB minimum");
    } else if info.c_total > 0 {
        println!("[FAIL] system drive below the 64 GB minimum");
        failed.push("System drive below 64 GB".into());
    } else {
        println!("[CHECK] system drive size could not be read");
        unsure.push("System drive size could not be read".into());
    }

    match reg_u32("SYSTEM\\CurrentControlSet\\Control", "PEFirmwareType") {
        Some(2) => println!("[OK] firmware is UEFI"),
        Some(1) => {
            println!("[FAIL] firmware is legacy BIOS - Windows 11 requires UEFI");
            failed.push("Legacy BIOS firmware - Windows 11 requires UEFI".into());
        }
        _ => {
            println!("[CHECK] UEFI state unknown (Windows 7 never writes this record - check BIOS boot mode)");
            unsure.push("UEFI not confirmed (check BIOS boot mode)".into());
        }
    }

    match reg_u32("SYSTEM\\CurrentControlSet\\Control\\SecureBoot\\State", "SecureBoot") {
        Some(1) => println!("[OK] Secure Boot enabled"),
        Some(0) => println!("[OK] Secure Boot capable (currently disabled - can be enabled in UEFI)"),
        _ => {
            println!("[CHECK] Secure Boot state unknown");
            unsure.push("Secure Boot not confirmed".into());
        }
    }

    match tpm_device_present() {
        Some(true) => match tpm_spec_via_powershell() {
            Some(ref spec) if spec.starts_with("2.0") => {
                println!("[OK] TPM 2.0 present (SpecVersion {})", spec)
            }
            Some(ref spec) if spec.starts_with("1.") => {
                println!("[FAIL] TPM {} found - Windows 11 requires TPM 2.0", spec);
                failed.push("TPM 2.0 required (found older TPM)".into());
            }
            _ => {
                println!("[CHECK] TPM device present, version unknown - run tpm.msc");
                unsure.push("TPM version not confirmed".into());
            }
        },
        Some(false) => {
            println!("[FAIL] no TPM device found");
            failed.push("TPM 2.0 required (no TPM device)".into());
        }
        None => {
            println!("[CHECK] TPM could not be determined");
            unsure.push("TPM could not be determined".into());
        }
    }

    println!("[note] GPU (DirectX 12 / WDDM 2.0) is not checked by this exe - use Check-Win11.ps1");
    println!("");
    if !failed.is_empty() {
        println!("VERDICT: NOT SUPPORTED for Windows 11.");
        for (i, r) in failed.iter().enumerate() {
            println!("  {}. {}", i + 1, r);
        }
        println!("A PC like this usually runs Windows 7 SP1 x64 perfectly - run  win7iso check .");
        println!("Official check: https://aka.ms/PCHealthCheck");
        return 1;
    }
    if !unsure.is_empty() {
        println!("VERDICT: POSSIBLY SUPPORTED - hard requirements pass, verify:");
        for (i, r) in unsure.iter().enumerate() {
            println!("  {}. {}", i + 1, r);
        }
        println!("Official check: https://aka.ms/PCHealthCheck");
        return 2;
    }
    println!("VERDICT: SUPPORTED - this PC meets the Windows 11 requirements.");
    println!("Confirm with PC Health Check: https://aka.ms/PCHealthCheck");
    0
}

fn cmd_kb() -> i32 {
    println!("KB UPDATE FIX - Windows 7 SP1 x64 (offline reference; all .msu files from");
    println!("https://catalog.update.microsoft.com  - pick the x64 package for each KB)");
    println!("");
    println!("Stage 1 - make Windows Update work again:");
    println!("  1. KB3020369  Servicing Stack Update (Apr 2015)   [prerequisite]");
    println!("  2. KB3172605  July 2016 update rollup");
    println!("     (or KB3125574 Convenience Rollup, installs slowly, after KB3020369)");
    println!("  3. KB3138612  Windows Update client fix (stops endless 'Checking for updates...')");
    println!("  -> REBOOT");
    println!("");
    println!("Stage 2 - SHA-2 support (mandatory: all 2019+ updates are SHA-2 signed):");
    println!("  4. KB4490628  Servicing Stack Update (Mar 2019)   [prerequisite]");
    println!("  5. KB4474419  SHA-2 code signing support");
    println!("  -> REBOOT");
    println!("");
    println!("Stage 3 - the final updates:");
    println!("  6. KB4536952  Servicing Stack Update (Jan 2020)");
    println!("  7. KB4534310  January 2020 Monthly Rollup - THE FINAL free Windows 7 update");
    println!("  -> REBOOT. done.");
    println!("");
    println!("Install each .msu:  wusa.exe \"C:\\updates\\Windows6.1-KBxxxxxxx-x64.msu\" /quiet /norestart");
    println!("Check installed:    wmic qfe get HotFixID,InstalledOn");
    println!("");
    println!("Notes: your ISO (dvd_u_677332) already contains KB2534111 - no action needed.");
    println!("       First Windows Update scan after Stage 1 can take 1-2 hours. Let it sit.");
    println!("       Optional extras: KB4535102 (.NET security rollup), KB4539602 (rollup fix).");
    0
}

// ---------------------------------------------------------------------------
// DLL dependency check: parse the PE import table and verify every imported
// DLL really exists on this system. Answers "is this missing-.dll error real?"
// ---------------------------------------------------------------------------
fn rd_u16(d: &[u8], off: usize) -> Option<u16> {
    if off + 2 <= d.len() {
        Some(u16::from_le_bytes([d[off], d[off + 1]]))
    } else {
        None
    }
}

fn rd_u32(d: &[u8], off: usize) -> Option<u32> {
    if off + 4 <= d.len() {
        Some(u32::from_le_bytes([d[off], d[off + 1], d[off + 2], d[off + 3]]))
    } else {
        None
    }
}

fn pe_import_dlls(path: &Path) -> Result<(&'static str, Vec<String>), String> {
    let data = std::fs::read(path).map_err(|e| format!("cannot read {}: {}", path.display(), e))?;
    if data.len() < 64 || &data[0..2] != b"MZ" {
        return Err("not a PE file (no MZ header)".into());
    }
    let pe = rd_u32(&data, 0x3C).ok_or("truncated PE")? as usize;
    if pe + 6 > data.len() || &data[pe..pe + 4] != b"PE\0\0" {
        return Err("not a PE file (no PE signature)".into());
    }
    let coff = pe + 4;
    let machine = rd_u16(&data, coff).ok_or("truncated COFF")?;
    let mach = match machine {
        0x8664 => "x64",
        0x014C => "x86",
        _ => "other",
    };
    let nsec = rd_u16(&data, coff + 2).ok_or("truncated COFF")? as usize;
    let optsz = rd_u16(&data, coff + 16).ok_or("truncated COFF")? as usize;
    let opt = coff + 20;
    let magic = rd_u16(&data, opt).ok_or("truncated optional header")?;
    // import directory = data directory index 1 (RVA, size)
    let dir_off = match magic {
        0x20B => opt + 112 + 8, // PE32+: dirs start at opt+112, each 8 bytes
        0x10B => opt + 96 + 8,  // PE32
        _ => return Err(format!("unknown optional header magic {:#x}", magic)),
    };
    let import_rva = rd_u32(&data, dir_off).ok_or("truncated data dirs")?;
    if import_rva == 0 {
        return Ok((mach, Vec::new()));
    }
    let rva_to_off = |rva: u32| -> Option<usize> {
        for i in 0..nsec {
            let e = opt + optsz + i * 40;
            let vs = rd_u32(&data, e + 8)? as u64;
            let va = rd_u32(&data, e + 12)? as u64;
            let rs = rd_u32(&data, e + 16)? as u64;
            let pr = rd_u32(&data, e + 20)? as u64;
            let vsize = if vs == 0 { rs } else { vs };
            if (rva as u64) >= va && (rva as u64) < va + vsize {
                return Some((rva as u64 - va + pr) as usize);
            }
        }
        None
    };
    let mut dlls = Vec::new();
    let mut desc = rva_to_off(import_rva).ok_or("bad import RVA")?;
    loop {
        let oft = match rd_u32(&data, desc) { Some(v) => v, None => break };
        let name_rva = match rd_u32(&data, desc + 12) { Some(v) => v, None => break };
        if oft == 0 && name_rva == 0 {
            break;
        }
        if let Some(no) = rva_to_off(name_rva) {
            let end = data[no..].iter().position(|&b| b == 0).map(|p| no + p).unwrap_or(no + 64);
            let s = String::from_utf8_lossy(&data[no..end.min(data.len())]).to_string();
            if !s.is_empty() {
                dlls.push(s);
            }
        }
        desc += 20;
        if dlls.len() > 64 || desc >= data.len() {
            break;
        }
    }
    Ok((mach, dlls))
}

#[cfg(windows)]
fn dll_system_dir(mach: &str) -> PathBuf {
    let windir = env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
    if mach == "x86" {
        PathBuf::from(windir).join("SysWOW64")
    } else {
        PathBuf::from(windir).join("System32")
    }
}

#[cfg(windows)]
fn dll_hint(name: &str) -> Option<&'static str> {
    let n = name.to_uppercase();
    if n.starts_with("API-MS-WIN-") || n.starts_with("EXT-MS-") {
        Some("API-set stub - resolved by the OS loader; if THIS shows as missing the OS itself is broken")
    } else if n.starts_with("VCRUNTIME140") || n.starts_with("MSVCP140") || n.starts_with("CONCRT140") {
        Some("Visual C++ runtime - install the VC++ 2015-2022 Redistributable (x64) from microsoft.com")
    } else if n == "WEBVIEW2LOADER.DLL" {
        Some("WebView2 loader - the app must ship it next to the exe, or install the WebView2 runtime (win7iso webview2)")
    } else if n == "D3DCOMPILER_47.DLL" || n == "DWRITE.DLL" {
        Some("ships via Windows Update (KB2670838 on Windows 7)")
    } else {
        None
    }
}

fn cmd_dll(a: &[String]) -> i32 {
    let o = parse_opts(a);
    let file = o
        .file
        .unwrap_or_else(|| env::current_exe().unwrap_or_else(|_| PathBuf::from("win7iso.exe")));
    println!("--- DLL dependency check ---");
    let (mach, dlls) = match pe_import_dlls(&file) {
        Ok(v) => v,
        Err(e) => {
            println!("[FAIL] {}", e);
            return 1;
        }
    };
    println!("File     : {}", file.display());
    println!("Platform : {}", mach);
    println!("Imports  : {} DLLs", dlls.len());
    println!("");

    #[cfg(windows)]
    {
        let sysdir = dll_system_dir(mach);
        let mut missing: Vec<String> = Vec::new();
        for d in &dlls {
            let present =
                sysdir.join(d).exists() || file.parent().map(|p| p.join(d).exists()).unwrap_or(false);
            if present {
                println!("  [OK]      {}", d);
            } else {
                println!("  [MISSING] {}", d);
                if let Some(h) = dll_hint(d) {
                    println!("              -> {}", h);
                }
                missing.push(d.clone());
            }
        }
        println!("");
        if dlls.is_empty() {
            println!("This file imports no DLLs.");
            0
        } else if missing.is_empty() {
            println!("VERDICT: ALL DLL dependencies are present.");
            println!("A 'missing .dll' error for THIS exe is NOT real. If some other program shows it,");
            println!("check that program instead:  win7iso dll -f C:\\path\\to\\program.exe");
            0
        } else {
            println!("VERDICT: {} DLL(s) really are missing -> the error is real.", missing.len());
            println!("Install the components listed above (all system DLLs should already exist).");
            1
        }
    }
    #[cfg(not(windows))]
    {
        println!("(present/missing check runs on Windows; DLL imports parsed here:)");
        for d in &dlls {
            println!("  {}", d);
        }
        0
    }
}

// ---------------------------------------------------------------------------
// WebView2 runtime check (registry detection) + Windows 7 install/update info
// ---------------------------------------------------------------------------
fn ver_major(pv: &str) -> Option<u32> {
    pv.split('.').next().and_then(|s| s.trim().parse().ok())
}

const WEBVIEW2_GUID: &str = "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";

#[cfg(windows)]
fn webview2_installed() -> Option<(String, &'static str)> {
    use win11check::{reg_string_hklm, reg_string_hkcu};
    let keys: [(&str, &str); 3] = [
        (
            &format!("SOFTWARE\\Microsoft\\EdgeUpdate\\Clients\\{}", WEBVIEW2_GUID),
            "HKLM (64-bit view)",
        ),
        (
            &format!("SOFTWARE\\WOW6432Node\\Microsoft\\EdgeUpdate\\Clients\\{}", WEBVIEW2_GUID),
            "HKLM (32-bit view)",
        ),
        (
            &format!("Software\\Microsoft\\EdgeUpdate\\Clients\\{}", WEBVIEW2_GUID),
            "HKCU (per-user)",
        ),
    ];
    for (k, src) in keys.iter() {
        let pv = if src.starts_with("HKLM") {
            reg_string_hklm(k, "pv")
        } else {
            reg_string_hkcu(k, "pv")
        };
        if let Some(v) = pv {
            return Some((v, src));
        }
    }
    None
}

fn download_bootstrapper() -> i32 {
    const BOOTSTRAP_URL: &str = "https://go.microsoft.com/fwlink/p/?LinkId=2124703";
    println!("Downloading the Evergreen Bootstrapper...");
    println!("  {}", BOOTSTRAP_URL);
    let agent = make_agent();
    match agent.get(BOOTSTRAP_URL).call() {
        Ok(resp) => {
            let out = PathBuf::from("MicrosoftEdgeWebview2Setup.exe");
            let file = match File::create(&out) {
                Ok(f) => f,
                Err(e) => {
                    println!("[FAIL] cannot create {}: {}", out.display(), e);
                    return 1;
                }
            };
            let mut w = BufWriter::with_capacity(256 * 1024, file);
            let mut reader = resp.into_reader();
            let mut buf = vec![0u8; 64 * 1024];
            let mut total: u64 = 0;
            let mut h2 = Sha256::new();
            loop {
                let n = match reader.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => n,
                    Err(e) => {
                        println!("[FAIL] download error: {}", e);
                        return 1;
                    }
                };
                if w.write_all(&buf[..n]).is_err() {
                    println!("[FAIL] write error");
                    return 1;
                }
                h2.update(&buf[..n]);
                total += n as u64;
            }
            drop(w);
            println!("Saved : {}", out.display());
            println!("  size   : {} bytes", total);
            println!("  sha256 : {}", hex(&h2.finalize()));
            println!("");
            println!("Now run it: double-click MicrosoftEdgeWebview2Setup.exe, or from cmd:");
            println!("  MicrosoftEdgeWebview2Setup.exe /silent /install");
            println!("(NOTE, verified Dec 2026: the CURRENT bootstrapper engine itself can pop");
            println!(" 'PackageIdFromFullName ... KERNEL32' on Windows 7. If that happens,");
            println!(" use the Update Catalog Build 109.0.1518.78 route - see  win7iso webview2 ).");
            0
        }
        Err(e) => {
            println!("[FAIL] could not download: {}", e);
            println!("Get it manually in a browser: {}", BOOTSTRAP_URL);
            1
        }
    }
}

fn cmd_webview2(a: &[String]) -> i32 {
    let wants_fix = a.iter().any(|s| s == "--fix" || s == "--get" || s == "--download");
    println!("--- WebView2 runtime check ---");
    #[cfg(windows)]
    let mut missing = false;
    #[cfg(not(windows))]
    let missing = false;
    #[cfg(windows)]
    let code = match webview2_installed() {
        Some((v, src)) => {
            println!("  Installed : version {}  ({})", v, src);
            match ver_major(&v) {
                Some(m) if m <= 109 => {
                    println!("  [OK] works on Windows 7. This runtime is FROZEN: 109 is the last");
                    println!("       version ever supporting Windows 7 (last security build 109.0.1518.140,");
                    println!("       critical fixes ended Oct 2023). It still runs fine.");
                    0
                }
                Some(m) => {
                    println!("  [WARN] version {} is NEWER than 109 - versions above 109 do NOT run", m);
                    println!("         on Windows 7 (Fixed versions >109 fail to start). This looks like a");
                    println!("         newer OS or a leftover install.");
                    2
                }
                None => {
                    println!("  [CHECK] version string '{}' not parseable", v);
                    2
                }
            }
        }
        None => {
            println!("  [MISSING] WebView2 runtime not found.");
            missing = true;
            1
        }
    };
    #[cfg(not(windows))]
    let code = {
        println!("  (registry detection runs on Windows)");
        2
    };

    println!("");
    println!("Windows 7 facts (Microsoft Edge Blog, Dec 2022 / Jan 2023):");
    println!("  - WebView2 Runtime 109 is the LAST version supporting Windows 7/8.1.");
    println!("  - Installing the Evergreen runtime on Windows 7 now installs version 109");
    println!("    by design (the bootstrapper is the 'fix' - it cannot install newer).");
    println!("  - Fixed Version packages above 109 fail to start on Windows 7.");
    println!("  - No new features or security updates after Oct 10, 2023 for Win7 runtimes.");
    println!("");
    println!("How to install on Windows 7 (VERIFIED after the 2026 updater breakage):");
    println!("  WORKING route - Update Catalog, Build 109.0.1518.78 (2023-era installer):");
    println!("    https://www.catalog.update.microsoft.com/Search.aspx?q=webview2%20Runtime%20version%20109");
    println!("    pick 'Version 109 Update for x64 based Editions (Build 109.0.1518.78)'");
    println!("    (~143 MB). The Download button gives the installer .exe DIRECTLY (no .cab):");
    println!("    microsoftedgestandaloneinstallerx64_402402f6...exe - it lands in your");
    println!("    Downloads/Desktop folder. Then in cmd, FROM THAT SAME FOLDER:");
    println!("      certutil -hashfile microsoftedgestandaloneinstallerx64_402402f6bb4b801ffdd039705423f20dbb347cd6.exe SHA1");
    println!("      (must print 402402f6bb4b801ffdd039705423f20dbb347cd6 - if not, re-download)");
    println!("      microsoftedgestandaloneinstallerx64_402402f6bb4b801ffdd039705423f20dbb347cd6.exe /silent /install");
    println!("    its engine predates the Win8+-only PackageIdFromFullName API, so it");
    println!("    installs runtime 109.0.1518.78 on Windows 7 without the popup.");
    println!("    'Unknown Installer Error' on double-click = corrupted download first,");
    println!("    re-download and hash-check; then try an ADMIN cmd; check the 'Windows");
    println!("    Installer' service is started (net start msiserver).");
    println!("  KNOWN BROKEN on Win7 (both pop 'PackageIdFromFullName ... KERNEL32'):");
    println!("    - the Evergreen Bootstrapper (its current updater engine is Win8+)");
    println!("    - the catalog 'Build 109.0.1518.140' package (newer updater wrapper)");
    println!("  FALLBACK without any installer: Fixed Version 109 as plain files");
    println!("    (nuget.org: Microsoft.WebView2.FixedVersionRuntime.109.0.1518.78.x64,");
    println!("    .nupkg = zip -> extract -> setx WEBVIEW2_BROWSER_EXECUTABLE_FOLDER to the");
    println!("    REAL extracted folder containing msedgewebview2.exe. Apps find it via that");
    println!("    env var; 'win7iso webview2' will still say MISSING - expected.)");
    println!("  Do NOT use Fixed Version packages above 109 on Windows 7 - they fail to start.");
    println!("");
    println!("Note: win7iso does NOT need WebView2 at all - it is a pure console tool.");

    if wants_fix {
        println!("");
        return download_bootstrapper();
    }
    if missing {
        use std::io::IsTerminal;
        if std::io::stdin().is_terminal() {
            print!("Download the bootstrapper now (needs internet)? [y/N]: ");
            let _ = std::io::Write::flush(&mut std::io::stdout());
            let mut ans = String::new();
            let _ = std::io::stdin().read_line(&mut ans);
            if ans.trim().eq_ignore_ascii_case("y") || ans.trim().eq_ignore_ascii_case("yes") {
                println!("");
                return download_bootstrapper();
            }
        }
    }
    code
}

fn cmd_download(agent: &Agent, a: &[String]) -> i32 {
    let o = parse_opts(a);
    let url = if o.url.is_empty() {
        match fresh_link(agent) {
            Ok(u) => u,
            Err(e) => {
                println!("[FAIL] {}", e);
                return 1;
            }
        }
    } else {
        o.url.clone()
    };
    println!("Link: {}", url);

    let out = o.outdir.join(ISO_NAME);
    if let Some(p) = out.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    match download(agent, &url, &out) {
        Ok(()) => {
            println!("Next: run  win7iso verify  before using the ISO.");
            0
        }
        Err(e) => {
            println!("[FAIL] {}", e);
            1
        }
    }
}

fn cmd_verify(a: &[String]) -> i32 {
    let o = parse_opts(a);
    let file = o.file.unwrap_or_else(|| o.outdir.join(ISO_NAME));
    match verify(&file) {
        Ok(()) => 0,
        Err(e) => {
            println!("[FAIL] {}", e);
            2
        }
    }
}

fn cmd_all(agent: &Agent, a: &[String]) -> i32 {
    let o = parse_opts(a);
    let url = if o.url.is_empty() {
        match fresh_link(agent) {
            Ok(u) => u,
            Err(e) => {
                println!("[FAIL] {}", e);
                return 1;
            }
        }
    } else {
        o.url.clone()
    };
    println!("Link: {}", url);

    let out = o.outdir.join(ISO_NAME);
    if let Some(p) = out.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    if let Err(e) = download(agent, &url, &out) {
        println!("[FAIL] {}", e);
        return 1;
    }
    match verify(&out) {
        Ok(()) => 0,
        Err(e) => {
            println!("[FAIL] {}", e);
            2
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    // No arguments = launched by double-click (or plain `win7iso` in cmd):
    // show the menu and KEEP the window open. With arguments = normal CLI.
    if args.len() < 2 {
        use std::io::IsTerminal;
        let agent = make_agent();
        if std::io::stdin().is_terminal() {
            exit(interactive(&agent));
        }
        usage();
        exit(2);
    }

    let agent = make_agent();
    let code = match args[1].to_lowercase().as_str() {
        "check" => cmd_check(),
        "win11" => cmd_win11(),
        "kb" => cmd_kb(),
        "dll" => cmd_dll(&args[2..]),
        "webview2" => cmd_webview2(&args[2..]),
        "download" => cmd_download(&agent, &args[2..]),
        "verify" => cmd_verify(&args[2..]),
        "all" => cmd_all(&agent, &args[2..]),
        "help" | "-h" | "--help" | "/?" => {
            usage();
            0
        }
        other => {
            println!("unknown command: {}", other);
            usage();
            2
        }
    };
    exit(code);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_list_supported() {
        assert_eq!(cpu_supported("Intel(R) Core(TM) i7-8565U CPU @ 1.80GHz"), "yes");
        assert_eq!(cpu_supported("Intel(R) Core(TM) i9-14900K"), "yes");
        assert_eq!(cpu_supported("Intel(R) Core(TM) i3-10100 CPU @ 3.60GHz"), "yes");
        assert_eq!(cpu_supported("Intel(R) Core(TM) i7-7820HQ CPU @ 2.90GHz"), "yes");
        assert_eq!(cpu_supported("AMD Ryzen 5 3600 6-Core Processor"), "yes");
        assert_eq!(cpu_supported("Intel(R) Core(TM) Ultra 7 155H"), "yes");
        assert_eq!(cpu_supported("Intel Xeon Gold 6154 CPU @ 3.00GHz"), "yes");
        assert_eq!(cpu_supported("Intel Xeon E5-2650 v2 @ 2.60GHz"), "yes");
        assert_eq!(cpu_supported("Intel Xeon E-2286M"), "yes");
        assert_eq!(cpu_supported("Intel Celeron N4100 @ 1.10GHz"), "yes");
        assert_eq!(cpu_supported("Intel Pentium Silver N5000 CPU @ 1.10GHz"), "yes");
        assert_eq!(cpu_supported("Intel Pentium Gold G5500 @ 3.80GHz"), "yes");
        assert_eq!(cpu_supported("AMD Athlon Gold 3150U with Radeon Graphics"), "yes");
        assert_eq!(cpu_supported("Intel N100"), "yes");
    }

    #[test]
    fn cpu_list_unsupported() {
        assert_eq!(cpu_supported("Intel(R) Core(TM) i5-4590 CPU @ 3.30GHz"), "no");
        assert_eq!(cpu_supported("Intel(R) Core(TM) i7-6700K CPU @ 4.00GHz"), "no");
        assert_eq!(cpu_supported("Intel(R) Core(TM)2 Duo CPU E8400 @ 3.00GHz"), "no");
        assert_eq!(cpu_supported("Intel(R) Pentium(R) CPU G4560 @ 3.50GHz"), "no");
        assert_eq!(cpu_supported("AMD FX(tm)-8350 Eight-Core Processor"), "no");
        assert_eq!(cpu_supported("AMD A8-7600 Radeon R7"), "no");
        assert_eq!(cpu_supported("Intel(R) Core(TM) i3 CPU 550 @ 3.20GHz"), "no");
        assert_eq!(cpu_supported("Intel Celeron N3060 @ 1.60GHz"), "no");
        assert_eq!(cpu_supported("Intel Xeon E3-1230 v3 @ 3.30GHz"), "unsure");
        assert_eq!(cpu_supported("Some very odd CPU"), "unsure");
    }

    #[test]
    fn size_helpers() {
        assert_eq!(gib(1024 * 1024 * 1024), 1.0);
        assert_eq!(mib(1024 * 1024 * 1024), 1024.0);
        assert_eq!(ISO_SIZE, 3_320_903_680);
    }

    #[test]
    fn version_parsing() {
        assert_eq!(ver_major("109.0.1518.140"), Some(109));
        assert_eq!(ver_major("140.0.3360.1"), Some(140));
        assert_eq!(ver_major("1.0.66.34"), Some(1));
        assert_eq!(ver_major(""), None);
        assert_eq!(ver_major("abc"), None);
    }

    #[test]
    fn pe_parser_rejects_garbage() {
        assert!(pe_import_dlls(Path::new("does-not-exist.exe")).is_err());
    }
}
