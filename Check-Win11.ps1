<#
.SYNOPSIS
  Check whether this PC is SUPPORTED for Windows 11 — TPM 2.0, Secure Boot, CPU generation, RAM, disk.

.DESCRIPTION
  Official Windows 11 requirements checked:
    - CPU    : 1 GHz+, 2+ cores, 64-bit, AND on Microsoft's supported CPU list
               (best-effort OFFLINE pattern check; for certainty use Microsoft PC Health Check)
    - RAM    : 4 GB+
    - Storage: 64 GB+ on the system drive
    - Firmware: UEFI + Secure Boot CAPABLE
    - TPM    : 2.0
    - GPU    : DirectX 12 with WDDM 2.0 driver (report only)
  Windows 11 Home additionally needs a Microsoft account + internet during setup (note only).
  Windows 11 24H2+ also needs CPUs with SSE4.2/POPCNT — all officially supported CPUs have them.

  Verdict: SUPPORTED / POSSIBLY SUPPORTED / NOT SUPPORTED.
  Runs on Windows PowerShell 2.0+ (Vista/7/8/10/11) and PowerShell 7 — auto-picks WMI or CIM.
  For full TPM/Secure Boot results, right-click PowerShell -> Run as Administrator.

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File .\Check-Win11.ps1
#>

$PC_HEALTH_CHECK_URL = "https://aka.ms/PCHealthCheck"
$WIN11_DL_URL        = "https://www.microsoft.com/software-download/windows11"

function Format-GB([long]$Bytes) { return [Math]::Round($Bytes / 1GB, 2) }

function Write-Row([string]$Item, [string]$Detail, [string]$Verdict, [string]$Color) {
    Write-Host ("  {0,-10} {1}" -f $Verdict, $Item) -ForegroundColor $Color -NoNewline
    Write-Host (": {0}" -f $Detail)
}

function Get-WmiCompat {
    # Works everywhere: prefers CIM (PowerShell 7 / Windows 11), falls back to WMI (PowerShell 2/5 on Windows 7).
    param([string]$Class, [string]$Filter, [string]$Namespace)
    $result = @()
    if (Get-Command Get-CimInstance -ErrorAction SilentlyContinue) {
        try {
            if ($Namespace -and $Filter) {
                $result = @(Get-CimInstance -Namespace $Namespace -ClassName $Class -Filter $Filter -ErrorAction SilentlyContinue)
            } elseif ($Namespace) {
                $result = @(Get-CimInstance -Namespace $Namespace -ClassName $Class -ErrorAction SilentlyContinue)
            } elseif ($Filter) {
                $result = @(Get-CimInstance -ClassName $Class -Filter $Filter -ErrorAction SilentlyContinue)
            } else {
                $result = @(Get-CimInstance -ClassName $Class -ErrorAction SilentlyContinue)
            }
        } catch { $result = @() }
        if ($result.Count -gt 0) { return $result }
    }
    try {
        if ($Namespace -and $Filter) {
            $result = @(Get-WmiObject -Namespace $Namespace -Class $Class -Filter $Filter -ErrorAction SilentlyContinue)
        } elseif ($Namespace) {
            $result = @(Get-WmiObject -Namespace $Namespace -Class $Class -ErrorAction SilentlyContinue)
        } elseif ($Filter) {
            $result = @(Get-WmiObject -Class $Class -Filter $Filter -ErrorAction SilentlyContinue)
        } else {
            $result = @(Get-WmiObject -Class $Class -ErrorAction SilentlyContinue)
        }
    } catch { $result = @() }
    return $result
}

function Test-CpuSupported([string]$Name) {
    # Best-effort offline check against Microsoft's Windows 11 supported CPU families.
    # Returns "yes" / "no" / "unsure". NOT a copy of the official list — verify with PC Health Check.
    $c = $Name -replace "\(R\)", "" -replace "\(TM\)", "" -replace "\(C\)", "" -replace "\s+", " "

    if ($c -match "Core Ultra") { return "yes" }
    if ($c -match "Core i[3579]") {
        if ($c -match "7820HQ") { return "yes" }   # rare 7th-gen exception on the official list
        if ($c -match "Core i[3579][\s\-]?(\d{4,5})") {
            $model = $Matches[1]
            if ($model.Length -eq 5 -and $model.StartsWith("1")) { return "yes" }  # 10xxx-14xxx
            if ($model.Length -eq 4 -and ($model.StartsWith("8") -or $model.StartsWith("9"))) { return "yes" }  # 8th/9th gen
            return "no"
        }
        return "no"   # 1st-gen Core i (3-digit models) etc.
    }
    if ($c -match "Xeon") {
        if ($c -match "Gold|Platinum|Silver|Bronze") { return "yes" }
        if ($c -match "E-\d{4}") { return "yes" }
        if ($c -match "E3") {
            if ($c -match "v[56]") { return "yes" }
            if ($c -match "v[234]") { return "unsure" }
            return "no"
        }
        if ($c -match "E5|E7") {
            if ($c -match "v[2-6]") { return "yes" }
            return "no"
        }
        return "unsure"
    }
    if ($c -match "Celeron") { if ($c -match "[NJ]4\d{3}") { return "yes" } ; return "no" }
    if ($c -match "Pentium") {
        if ($c -match "Silver [NJ]5\d{3}") { return "yes" }
        if ($c -match "Gold [G]?[567]\d{3}") { return "yes" }
        if ($c -match "4410|4415|5405|5406|6405|6500") { return "yes" }
        return "no"
    }
    if ($c -match "N100|N150|N200|N250|N305|N95|N97") { return "yes" }
    if ($c -match "Atom") { if ($c -match "x7-E39") { return "yes" } ; return "no" }
    if ($c -match "Ryzen|Threadripper") { return "yes" }
    if ($c -match "EPYC") { return "yes" }
    if ($c -match "Athlon") { if ($c -match "Gold 31\d{2}|Silver 30\d{2}") { return "yes" } ; return "no" }
    if ($c -match "Core 2|Pentium D|Celeron M|Turion|FX |A[468]-|A1[02]-|A12-") { return "no" }
    return "unsure"
}

Write-Host ""
Write-Host "=====================================================" -ForegroundColor Cyan
Write-Host "        Windows 11 eligibility check (Supported?)    " -ForegroundColor Cyan
Write-Host "=====================================================" -ForegroundColor Cyan

$failed  = @()   # hard failures -> NOT SUPPORTED
$unsure  = @()   # items needing manual/elevated verification -> POSSIBLY SUPPORTED

# ---------------------------------------------------------------------------
# OS info
# ---------------------------------------------------------------------------
$already11 = $false
try {
    $os = Get-WmiCompat -Class "Win32_OperatingSystem" | Select-Object -First 1
    $osArch = ""
    try { $osArch = $os.OSArchitecture } catch { $osArch = "" }
    if (-not $osArch) {
        if ($env:PROCESSOR_ARCHITECTURE -match "64") { $osArch = "64-bit" } else { $osArch = "32-bit" }
    }
    Write-Host ""
    Write-Host "--- Current OS ---"
    Write-Host "  Running now : $($os.Caption) ($osArch), build $($os.BuildNumber)"
    if ($os.Caption -match "Windows 11") { $already11 = $true }
} catch { }

# ---------------------------------------------------------------------------
# CPU
# ---------------------------------------------------------------------------
Write-Host ""
Write-Host "--- CPU ---"
$cpuName = ""
$cpuCores = 0
$cpuMhz = 0
$cpu64 = $false
try {
    $cpus = Get-WmiCompat -Class "Win32_Processor"
    foreach ($c in $cpus) {
        if (-not $cpuName) { $cpuName = $c.Name }
        $cpuCores += $c.NumberOfCores
        if ($c.MaxClockSpeed -gt $cpuMhz) { $cpuMhz = $c.MaxClockSpeed }
        if ($c.Architecture -eq 9) { $cpu64 = $true }
        if ("$($c.Name) $($c.Description)" -match "EM64T|Intel64|AMD64|x64") { $cpu64 = $true }
    }
} catch { }
$ghz = [Math]::Round($cpuMhz / 1000.0, 2)
Write-Host "  Model     : $cpuName"
Write-Host "  Clock     : $ghz GHz"
Write-Host "  Cores     : $cpuCores"

if (-not $cpuName) {
    $unsure += "CPU could not be read (run PowerShell as Administrator)"
} else {
    if ($cpu64 -and $cpuCores -ge 2 -and $cpuMhz -ge 1000) {
        Write-Row "Minimums" "$ghz GHz, $cpuCores cores, 64-bit" "PASS" "Green"
    } else {
        Write-Row "Minimums" "$ghz GHz, $cpuCores cores, 64-bit=$cpu64 - need 1 GHz+, 2+ cores, 64-bit" "FAIL" "Red"
        $failed += "CPU below Windows 11 minimum (1 GHz+, 2+ cores, 64-bit)"
    }
    $cpuList = Test-CpuSupported $cpuName
    if ($cpuList -eq "yes") {
        Write-Row "CPU list" "on Microsoft's supported list (offline best-effort check)" "PASS" "Green"
    } elseif ($cpuList -eq "no") {
        Write-Row "CPU list" "NOT on Microsoft's supported list (8th-gen Intel / Ryzen 1000+ / newer needed)" "FAIL" "Red"
        $failed += "CPU not on Microsoft's Windows 11 supported list (best-effort offline check)"
    } else {
        Write-Row "CPU list" "could not tell - verify with Microsoft PC Health Check" "CHECK" "Yellow"
        $unsure += "CPU model not recognized by the offline list - verify with PC Health Check"
    }
}

# ---------------------------------------------------------------------------
# RAM
# ---------------------------------------------------------------------------
Write-Host ""
Write-Host "--- RAM ---"
$ramBytes = 0
try {
    $cs = Get-WmiCompat -Class "Win32_ComputerSystem" | Select-Object -First 1
    $ramBytes = [long]$cs.TotalPhysicalMemory
} catch { }
$ramGB = Format-GB $ramBytes
Write-Host ("  Installed : {0} GB" -f $ramGB)
if ($ramBytes -ge 4GB) {
    Write-Row "RAM" "$ramGB GB - meets the 4 GB minimum" "PASS" "Green"
} elseif ($ramBytes -gt 0) {
    Write-Row "RAM" "$ramGB GB - BELOW the 4 GB minimum" "FAIL" "Red"
    $failed += "RAM below 4 GB"
} else {
    $unsure += "RAM could not be read"
}

# ---------------------------------------------------------------------------
# Storage (system drive, needs to be 64 GB+)
# ---------------------------------------------------------------------------
Write-Host ""
Write-Host "--- Storage ---"
$sysSize = 0
$sysFree = 0
$sysLetter = $env:SystemDrive
try {
    $disks = Get-WmiCompat -Class "Win32_LogicalDisk" -Filter "DeviceID = '$sysLetter'"
    foreach ($d in $disks) { $sysSize = [long]$d.Size; $sysFree = [long]$d.FreeSpace }
} catch { }
$sizeGB = Format-GB $sysSize
$freeGB = Format-GB $sysFree
Write-Host ("  Drive {0} : {1} GB total, {2} GB free" -f $sysLetter, $sizeGB, $freeGB)
if ($sysSize -ge 64GB) {
    Write-Row "Storage" "$sizeGB GB system drive - meets the 64 GB minimum" "PASS" "Green"
} elseif ($sysSize -gt 0) {
    Write-Row "Storage" "$sizeGB GB system drive - BELOW the 64 GB minimum" "FAIL" "Red"
    $failed += "System drive smaller than 64 GB"
} else {
    $unsure += "System drive size could not be read"
}

# ---------------------------------------------------------------------------
# Firmware: UEFI?
# ---------------------------------------------------------------------------
Write-Host ""
Write-Host "--- Firmware ---"
$fwType = $null
try {
    $fwType = (Get-ItemProperty -Path "HKLM:\SYSTEM\CurrentControlSet\Control" -Name "PEFirmwareType" -ErrorAction SilentlyContinue).PEFirmwareType
} catch { $fwType = $null }
if ($fwType -eq 2) {
    Write-Row "Firmware" "UEFI" "PASS" "Green"
} elseif ($fwType -eq 1) {
    Write-Row "Firmware" "legacy BIOS - Windows 11 requires UEFI" "FAIL" "Red"
    $failed += "BIOS firmware - Windows 11 requires UEFI"
} else {
    Write-Row "Firmware" "unknown / legacy BIOS (older OS) - Windows 11 requires UEFI" "FAIL" "Red"
    $failed += "UEFI could not be confirmed (legacy BIOS era system)"
}

# ---------------------------------------------------------------------------
# Secure Boot capable?
# ---------------------------------------------------------------------------
$sbCapable = $false
$sbEnabled = $false
$sbKnown   = $false
if (Get-Command Confirm-SecureBootUEFI -ErrorAction SilentlyContinue) {
    try {
        $sbEnabled = Confirm-SecureBootUEFI
        $sbCapable = $true
        $sbKnown = $true
    } catch { $sbKnown = $false }
}
if (-not $sbKnown) {
    try {
        $sbReg = (Get-ItemProperty -Path "HKLM:\SYSTEM\CurrentControlSet\Control\SecureBoot\State" -Name "SecureBoot" -ErrorAction SilentlyContinue).SecureBoot
        if ($sbReg -eq 1) { $sbCapable = $true; $sbEnabled = $true; $sbKnown = $true }
        elseif ($sbReg -eq 0) { $sbCapable = $true; $sbEnabled = $false; $sbKnown = $true }
    } catch { $sbKnown = $false }
}
if ($sbKnown) {
    if ($sbEnabled) {
        Write-Row "Secure Boot" "capable and enabled" "PASS" "Green"
    } else {
        Write-Row "Secure Boot" "capable (currently disabled - enable in UEFI settings)" "PASS" "Green"
    }
} else {
    if ($fwType -eq 2) {
        Write-Row "Secure Boot" "state unknown (run PowerShell as Administrator)" "CHECK" "Yellow"
        $unsure += "Secure Boot state unknown - re-run elevated or check with PC Health Check"
    }
    # if firmware is not even UEFI, the firmware FAIL above already covers it
}

# ---------------------------------------------------------------------------
# TPM 2.0
# ---------------------------------------------------------------------------
Write-Host ""
Write-Host "--- TPM ---"
$tpm = $null
try {
    $tpm = Get-WmiCompat -Class "Win32_Tpm" -Namespace "root\cimv2\security\microsofttpm" | Select-Object -First 1
} catch { $tpm = $null }
if ($tpm) {
    $spec = "$($tpm.SpecVersion)"
    Write-Host "  TPM found : version $spec"
    if ($spec -match "^2\.0") {
        Write-Row "TPM" "TPM 2.0 present" "PASS" "Green"
    } else {
        Write-Row "TPM" "TPM $spec found - but Windows 11 requires TPM 2.0" "FAIL" "Red"
        $failed += "TPM 2.0 required (found TPM 1.2 or older)"
    }
} else {
    Write-Row "TPM" "TPM 2.0 could not be confirmed (no TPM, disabled in firmware, or PowerShell not elevated)" "CHECK" "Yellow"
    $unsure += "TPM 2.0 not confirmed - run elevated, or check tpm.msc, or use PC Health Check"
}

# ---------------------------------------------------------------------------
# GPU (report only)
# ---------------------------------------------------------------------------
Write-Host ""
Write-Host "--- Graphics (report only) ---"
try {
    $gpus = Get-WmiCompat -Class "Win32_VideoController"
    foreach ($g in $gpus) {
        $dm = "$($g.DriverModel)"
        $extra = ""
        if ($dm -ne "") {
            if ($dm -match "^[23]\.\d|^2\.\d") { $extra = "  [WDDM $dm - DX12-class, good]" }
            else { $extra = "  [WDDM $dm]" }
        }
        Write-Host "  $($g.Name)$extra"
    }
    Write-Host "  Requirement: DirectX 12 with WDDM 2.0 driver."
} catch { }

# ---------------------------------------------------------------------------
# Verdict
# ---------------------------------------------------------------------------
Write-Host ""
Write-Host "=====================================================" -ForegroundColor Cyan

if ($already11) {
    Write-Host "  VERDICT: SUPPORTED - this PC is already running Windows 11." -ForegroundColor Green
    exit 0
}

if ($failed.Count -gt 0) {
    Write-Host "  VERDICT: NOT SUPPORTED for Windows 11." -ForegroundColor Red
    Write-Host ""
    Write-Host "  Reasons:" -ForegroundColor Red
    $i = 1
    foreach ($r in $failed) {
        Write-Host ("    {0}. {1}" -f $i, $r)
        $i++
    }
    Write-Host ""
    Write-Host "  Good news: a PC like this usually runs Windows 7 SP1 x64 perfectly -"
    Write-Host "  run Check-System.ps1, download the ISO, then follow KB-UPDATE-FIX.md."
    Write-Host ""
    Write-Host "  Official check: Microsoft PC Health Check  $PC_HEALTH_CHECK_URL"
    exit 1
}

if ($unsure.Count -gt 0) {
    Write-Host "  VERDICT: POSSIBLY SUPPORTED - hard requirements all pass, verify these:" -ForegroundColor Yellow
    $i = 1
    foreach ($r in $unsure) {
        Write-Host ("    {0}. {1}" -f $i, $r)
        $i++
    }
    Write-Host ""
    Write-Host "  Confirm with Microsoft PC Health Check:  $PC_HEALTH_CHECK_URL"
    Write-Host "  Then upgrade from:  $WIN11_DL_URL"
    exit 2
}

Write-Host "  VERDICT: SUPPORTED - this PC meets the Windows 11 requirements." -ForegroundColor Green
Write-Host ""
Write-Host "  Confirm with Microsoft PC Health Check:  $PC_HEALTH_CHECK_URL"
Write-Host "  Then upgrade from:  $WIN11_DL_URL"
exit 0
