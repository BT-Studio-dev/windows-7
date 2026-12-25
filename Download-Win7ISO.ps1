<#
.SYNOPSIS
  Download + verify the Windows 7 SP1 Ultimate x64 ISO (en_windows_7_ultimate_with_sp1_x64_dvd_u_677332.iso).

.DESCRIPTION
  1. Grabs a FRESH download link from the os.click page every run (their links expire).
     Or you can paste your own fresh link with -Url "https://dl.os.click/..."
  2. Downloads with BITS if available (shows progress, auto-resumes), falls back to
     WebClient with a live progress display.
  3. Verifies: exact size + SHA-1 + MD5 + SHA-256 against the official Microsoft values.
  4. Prints the size in every format: bytes, GB (Windows style), MB (Windows style),
     and decimal (SI) GB / MB.

  Works on PowerShell 2.0+ (bare Windows 7) and on any newer Windows.

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File .\Download-Win7ISO.ps1
.EXAMPLE
  powershell -ExecutionPolicy Bypass -File .\Download-Win7ISO.ps1 -Url "https://dl.os.click/OS/NT6.1/7601.17514/client/en_windows_7_ultimate_with_sp1_x64_dvd_u_677332.iso?md5=...&expires=..."
.EXAMPLE
  powershell -ExecutionPolicy Bypass -File .\Download-Win7ISO.ps1 -VerifyOnly   # just verify a file already in this folder
#>

param(
    [string]$Url = "",
    [string]$OutDir = ".",
    [string]$OutFile = "",
    [switch]$VerifyOnly,
    [switch]$NoVerify
)

# ---------------------------------------------------------------------------
# Official Microsoft file facts (verified: archive.org + HeiDoc + os.click)
# ---------------------------------------------------------------------------
$ISO_NAME  = "en_windows_7_ultimate_with_sp1_x64_dvd_u_677332.iso"
$ISO_SIZE  = 3320903680                                  # exact bytes
$SHA1_EXP  = "36AE90DEFBAD9D9539E649B193AE573B77A71C83"
$MD5_EXP   = "C9F7ECB768ACB82DAACF5030E14B271E"
$SHA256EXP = "36F4FA2416D0982697AB106E3A72D2E120DBCDB6CC54FD3906D06120D0653808"
$PAGE_URL  = "https://os.click/en/Windows:Windows_7:7601.17514:Ultimate:en:x64"

function Format-Size([long]$Bytes) {
    $gbBin = [Math]::Round($Bytes / 1GB, 2)
    $mbBin = [Math]::Round($Bytes / 1MB, 0)
    $gbDec = [Math]::Round($Bytes / 1000000000, 2)
    $mbDec = [Math]::Round($Bytes / 1000000, 1)
    "  bytes   : {0:N0}"     -f $Bytes
    "  GB      : {0} GB  (Windows/Explorer style, 1024-based GiB)" -f $gbBin
    "  MB      : {0:N0} MB  (Windows style, 1024-based MiB)" -f $mbBin
    "  GB (SI) : {0} GB  (decimal, 1000-based)" -f $gbDec
    "  MB (SI) : {0} MB  (decimal, 1000-based)" -f $mbDec
}

function Get-HashCompat([string]$Path, [string]$Algo) {
    # Get-FileHash needs PowerShell 4+. Fallback = streaming .NET hash (works on PS 2.0).
    if (Get-Command Get-FileHash -ErrorAction SilentlyContinue) {
        return (Get-FileHash -Path $Path -Algorithm $Algo).Hash
    }
    $algoName = "System.Security.Cryptography." + $Algo + "Managed"
    $algoObj = New-Object $algoName
    $stream  = New-Object System.IO.FileStream($Path, [System.IO.FileMode]::Open,
                [System.IO.FileAccess]::Read, [System.IO.FileShare]::Read)
    try {
        $buf = New-Object byte[] 4194304
        $finalized = $false
        while ($true) {
            $n = $stream.Read($buf, 0, $buf.Length)
            if ($n -le 0) { break }
            if ($n -eq $buf.Length) {
                $null = $algoObj.TransformBlock($buf, 0, $n, $null, 0)
            } else {
                $tail = New-Object byte[] $n
                [Array]::Copy($buf, $tail, $n)
                $null = $algoObj.TransformFinalBlock($tail, 0, $n)
                $finalized = $true
            }
        }
        if (-not $finalized) { $null = $algoObj.TransformFinalBlock($buf, 0, 0) }
        return [BitConverter]::ToString($algoObj.Hash).Replace("-", "")
    } finally {
        $stream.Close()
        $algoObj.Clear()
    }
}

function Write-Header([string]$Text) {
    Write-Host ""
    Write-Host "=== $Text ===" -ForegroundColor Cyan
}

# ---------------------------------------------------------------------------
# Resolve the local file path (works for both download and -VerifyOnly)
# ---------------------------------------------------------------------------
if ($OutFile -eq "") { $OutFile = Join-Path $OutDir $ISO_NAME }
$OutFile = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutFile)

# ---------------------------------------------------------------------------
# Resolve the download URL
# ---------------------------------------------------------------------------
if (-not $VerifyOnly) {
    Write-Header "STEP 1 - Fresh download link"
    if ($Url -eq "") {
        Write-Host "Fetching a fresh link from: $PAGE_URL"
        Write-Host "(os.click links expire, so never reuse an old one)"
        try {
            # Some hosts reject old TLS defaults; allow TLS 1.2 when the runtime knows it.
            try {
                $spType = [System.Net.SecurityProtocolType]
                if ([Enum]::IsDefined($spType, 3072)) {
                    [System.Net.ServicePointManager]::SecurityProtocol =
                        ([Enum]::ToObject($spType, 3072)) -bor [System.Net.ServicePointManager]::SecurityProtocol
                }
            } catch { }

            $wc = New-Object System.Net.WebClient
            $html = $wc.DownloadString($PAGE_URL)
            $html = $html.Replace("&amp;", "&")
            $m = [regex]::Match($html, 'href="(https://dl\.os\.click/[^"]+?\.iso\?[^"]+)"')
            if (-not $m.Success) {
                Write-Host "Could not find a download link on the page (layout changed?)." -ForegroundColor Yellow
                Write-Host "Open this page in a browser, copy the ISO link, then run again with:" -ForegroundColor Yellow
                Write-Host "  powershell -ExecutionPolicy Bypass -File .\Download-Win7ISO.ps1 -Url `"PASTE_LINK_HERE`"" -ForegroundColor Yellow
                exit 1
            }
            $Url = $m.Groups[1].Value
        } catch {
            Write-Host "Could not reach os.click: $($_.Exception.Message)" -ForegroundColor Yellow
            Write-Host "Open the page in a browser, copy the ISO link, then run again with -Url." -ForegroundColor Yellow
            exit 1
        }
    }
    Write-Host "Link acquired:" -ForegroundColor Green
    Write-Host "  $Url"
}

# ---------------------------------------------------------------------------
# Download
# ---------------------------------------------------------------------------
if (-not $VerifyOnly) {
    Write-Header "STEP 2 - Download"

    Write-Host "Target : $OutFile"
    Write-Host "Expected size:"
    Format-Size $ISO_SIZE

    $done = $false

    # --- Preferred: BITS (progress + auto-resume, built into Windows Vista/7/8/10/11)
    try {
        Import-Module BitsTransfer -ErrorAction Stop
        $existing = Get-BitsTransfer -ErrorAction SilentlyContinue |
            Where-Object { $_.JobItems -ne $null } |
            Where-Object { $_.JobItems.LocalName -eq $OutFile }
        if ($existing) {
            Write-Host "Found an interrupted BITS job - resuming it..."
            $existing | Resume-BitsTransfer -ErrorAction SilentlyContinue
            $existing | Complete-BitsTransfer   -ErrorAction SilentlyContinue
            if (Test-Path $OutFile) { $done = $true }
        } else {
            Write-Host "Downloading with BITS (progress bar below)..."
            Start-BitsTransfer -Source $Url -Destination $OutFile -DisplayName "Windows 7 SP1 x64 ISO"
            $done = $true
        }
    } catch {
        Write-Host "BITS unavailable or failed ($($_.Exception.Message)). Using WebClient fallback." -ForegroundColor Yellow
    }

    # --- Fallback: WebClient / HttpWebRequest with live progress
    if (-not $done -and -not (Test-Path $OutFile)) {
        try {
            $req = [System.Net.HttpWebRequest]::Create($Url)
            $req.Method = "GET"
            $req.AllowAutoRedirect = $true
            $resp = $req.GetResponse()
            $respStream = $resp.GetResponseStream()
            $fs = New-Object System.IO.FileStream($OutFile, [System.IO.FileMode]::Create)
            $buf = New-Object byte[] 1048576
            $total = 0
            $last = [DateTime]::UtcNow
            while ($true) {
                $n = $respStream.Read($buf, 0, $buf.Length)
                if ($n -le 0) { break }
                $fs.Write($buf, 0, $n)
                $total += $n
                if (([DateTime]::UtcNow - $last).TotalMilliseconds -gt 1500) {
                    $last = [DateTime]::UtcNow
                    $pct = 0
                    if ($ISO_SIZE -gt 0) { $pct = [int](100 * $total / $ISO_SIZE) }
                    $gb = [Math]::Round($total / 1GB, 2)
                    Write-Progress -Activity "Downloading Windows 7 SP1 x64 ISO" `
                        -Status ("{0} GB of 3.09 GB ({1}%)" -f $gb, $pct) `
                        -PercentComplete ([Math]::Min($pct, 100))
                }
            }
            $fs.Close(); $respStream.Close(); $resp.Close()
            Write-Progress -Activity "Downloading Windows 7 SP1 x64 ISO" -Completed
            $done = $true
        } catch {
            Write-Host "WebClient download failed: $($_.Exception.Message)" -ForegroundColor Yellow
        }
    }

    if (-not $done -or -not (Test-Path $OutFile)) {
        Write-Host ""
        Write-Host "Download did not finish. Fix ideas:" -ForegroundColor Yellow
        Write-Host "  - Re-run this script (BITS resumes automatically)."
        Write-Host "  - Or open the os.click page in a browser and download manually."
        exit 1
    }
    Write-Host "Download finished." -ForegroundColor Green
}

# ---------------------------------------------------------------------------
# Verify
# ---------------------------------------------------------------------------
if (-not $NoVerify) {
    Write-Header "STEP 3 - Verify"

    if (-not (Test-Path $OutFile)) {
        Write-Host "File not found: $OutFile" -ForegroundColor Red
        Write-Host "Put the ISO in this folder (or pass -OutFile C:\path\to\file.iso) and re-run with -VerifyOnly."
        exit 1
    }

    $fi = Get-Item $OutFile
    $size = $fi.Length
    Write-Host "File  : $($fi.Name)"
    Write-Host "Size check:"
    Write-Host ("  expected : {0:N0} bytes" -f $ISO_SIZE)
    Write-Host ("  actual   : {0:N0} bytes" -f $size)

    $sizeOk = ($size -eq $ISO_SIZE)
    if ($sizeOk) {
        Write-Host "  [OK] size matches" -ForegroundColor Green
    } else {
        Write-Host "  [FAIL] size mismatch - the file is incomplete or wrong!" -ForegroundColor Red
        Write-Host "  Expected size in every format:"
        Format-Size $ISO_SIZE
        Write-Host "  Actual size in every format:"
        Format-Size $size
    }

    $hashOk = $false
    if ($sizeOk) {
        Write-Host "Hashing (this takes a few minutes on old hardware, it reads all 3.09 GB twice)..."
        $sha1  = Get-HashCompat $OutFile "SHA1"
        $md5   = Get-HashCompat $OutFile "MD5"
        $sha256 = Get-HashCompat $OutFile "SHA256"

        Write-Host ("  SHA-1   expected : {0}" -f $SHA1_EXP)
        Write-Host ("  SHA-1   actual   : {0}" -f $sha1)
        Write-Host ("  MD5     expected : {0}" -f $MD5_EXP)
        Write-Host ("  MD5     actual   : {0}" -f $md5)
        Write-Host ("  SHA-256 expected : {0}" -f $SHA256EXP)
        Write-Host ("  SHA-256 actual   : {0}" -f $sha256)

        $hashOk = ($sha1 -ieq $SHA1_EXP) -and ($md5 -ieq $MD5_EXP) -and ($sha256 -ieq $SHA256EXP)
        if ($hashOk) {
            Write-Host "  [OK] all hashes match - this is the genuine Microsoft ISO" -ForegroundColor Green
        } else {
            Write-Host "  [FAIL] hash mismatch - DO NOT USE this file. Delete it and download again." -ForegroundColor Red
        }
    }

    if (-not ($sizeOk -and $hashOk)) { exit 2 }
}

# ---------------------------------------------------------------------------
# Summary
# ---------------------------------------------------------------------------
Write-Header "RESULT"
Write-Host "$ISO_NAME" -ForegroundColor White
Write-Host ""
Format-Size $ISO_SIZE
Write-Host ""
Write-Host "Next: make a bootable USB (Rufus) or burn to a single-layer DVD, then see KB-UPDATE-FIX.md after install."
exit 0
