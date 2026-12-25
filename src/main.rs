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
    println!("win7iso 1.2 - Windows 7 SP1 Ultimate x64 ISO tool (runs on Windows 7, low CPU/RAM)");
    println!("");
    println!("  win7iso check              CPU / RAM / disk check for Windows 7 x64");
    println!("  win7iso win11              Windows 11 eligibility check (TPM / Secure Boot / CPU list / RAM / disk)");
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
        println!("  win7iso 1.2 - Windows 7 SP1 Ultimate x64 ISO tool");
        println!("=====================================================");
        println!("  1) Check this PC for Windows 7 x64   (CPU / RAM / disk)");
        println!("  2) Check Windows 11 eligibility      (TPM / Secure Boot / CPU)");
        println!("  3) Download the ISO                  (fresh link, 3.09 GB, resumable)");
        println!("  4) Verify the ISO                    (size + SHA-1 / MD5 / SHA-256)");
        println!("  5) Download + verify");
        println!("  6) Show the KB update-fix list");
        println!("  7) Command line help");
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
            "3" => last_code = cmd_download(agent, &[]),
            "4" => last_code = cmd_verify(&[]),
            "5" => last_code = cmd_all(agent, &[]),
            "6" => last_code = cmd_kb(),
            "7" => {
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
    if info.ram < 2 * 1024 * 1024 * 1024 {
        println!("[FAIL] RAM below the 2 GB minimum for x64 (x86 ISO needs 1 GB).");
        ok = false;
    } else {
        println!("[OK] RAM meets the 2 GB minimum for x64 (4 GB+ recommended).");
    }
    if info.c_free < 20 * 1024 * 1024 * 1024 {
        println!("[FAIL] C: has less than the 20 GB free needed for x64.");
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
}
