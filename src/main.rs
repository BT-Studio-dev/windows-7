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
    println!("win7iso 1.0 - Windows 7 SP1 Ultimate x64 ISO tool (runs on Windows 7, low CPU/RAM)");
    println!("");
    println!("  win7iso check              CPU / RAM / disk check for Windows 7 x64");
    println!("  win7iso download           fresh os.click link + download the 3.09 GB ISO (resumable)");
    println!("  win7iso verify             size (3,320,903,680 bytes) + SHA-1 + MD5 + SHA-256");
    println!("  win7iso all                download + verify");
    println!("");
    println!("  options: --url LINK    use this download link (from the os.click page)");
    println!("           -o DIR        download folder (default: current folder)");
    println!("           -f FILE       file to verify (default: the ISO in the current folder)");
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
    if args.len() < 2 {
        usage();
        exit(2);
    }
    let agent = make_agent();
    let code = match args[1].to_lowercase().as_str() {
        "check" => cmd_check(),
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
