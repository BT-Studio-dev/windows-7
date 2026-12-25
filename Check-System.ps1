<#
.SYNOPSIS
  Check this PC's CPU / RAM / disk / GPU against the official Windows 7 SP1 x64 requirements
  before you spend 3.09 GB of bandwidth on the ISO.

.DESCRIPTION
  Requirements checked (official Microsoft minimums for Windows 7 x64):
    - CPU    : 1 GHz+ x64-capable processor
    - RAM    : 2 GB  (4 GB+ recommended)
    - Disk   : 20 GB free space on the install drive (16 GB for 32-bit)
    - GPU    : DirectX 9 capable with WDDM 1.0 driver (report only)

  Runs on Windows XP / Vista / 7 / 8 / 10 / 11 with PowerShell 2.0+.
  No admin rights needed.

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File .\Check-System.ps1
#>

function Format-GB([long]$Bytes) { return [Math]::Round($Bytes / 1GB, 2) }

function Write-Row([string]$Item, [string]$Detail, [string]$Verdict, [string]$Color) {
    Write-Host ("  {0,-10} {1}" -f $Verdict, $Item) -ForegroundColor $Color -NoNewline
    Write-Host (": {0}" -f $Detail)
}

function Get-WmiCompat {
    # Works everywhere: prefers CIM (PowerShell 7 / Windows 10/11), falls back to WMI (PowerShell 2/5 on Windows 7).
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

Write-Host ""
Write-Host "=====================================================" -ForegroundColor Cyan
Write-Host "  System check for Windows 7 SP1 Ultimate x64 install" -ForegroundColor Cyan
Write-Host "=====================================================" -ForegroundColor Cyan

# ---------------------------------------------------------------------------
# CPU
# ---------------------------------------------------------------------------
Write-Host ""
Write-Host "--- CPU ---"
$cpuOk = $false
$cpu64 = $false
try {
    $cpus = Get-WmiCompat -Class "Win32_Processor"
    foreach ($c in $cpus) {
        $ghz = [Math]::Round($c.MaxClockSpeed / 1000.0, 2)
        $desc = "$($c.Name) / $($c.Description)"
        Write-Host "  Model     : $desc"
        Write-Host "  Clock     : $ghz GHz"
        Write-Host "  Cores     : $($c.NumberOfCores)  (Logical: $($c.NumberOfLogicalProcessors))"
        if ($c.Architecture -eq 9) { $cpu64 = $true }
        if ($desc -match "EM64T|Intel64|AMD64|x64") { $cpu64 = $true }
        if ($c.MaxClockSpeed -ge 1000) { $cpuOk = $true }
    }
} catch {
    Write-Host "  Could not read CPU info: $($_.Exception.Message)" -ForegroundColor Yellow
}

if ($cpu64) {
    Write-Row "x64-capable" "yes - 64-bit CPU, the x64 ISO will run here" "PASS" "Green"
} else {
    Write-Row "x64-capable" "NO - this CPU cannot run 64-bit Windows. Use the x86 (32-bit) ISO instead." "FAIL" "Red"
}
if ($cpuOk) {
    Write-Row "CPU speed" ">= 1 GHz" "PASS" "Green"
} else {
    Write-Row "CPU speed" "below 1 GHz - too slow for Windows 7" "FAIL" "Red"
}

# ---------------------------------------------------------------------------
# RAM
# ---------------------------------------------------------------------------
Write-Host ""
Write-Host "--- RAM ---"
$ramBytes = 0
$ramOk = $false
try {
    $cs = Get-WmiCompat -Class "Win32_ComputerSystem"
    $ramBytes = [long]$cs.TotalPhysicalMemory
    Write-Host ("  Installed : {0} GB ({1:N0} bytes)" -f (Format-GB $ramBytes), $ramBytes)
    try {
        $sticks = Get-WmiCompat -Class "Win32_PhysicalMemory"
        foreach ($s in $sticks) {
            Write-Host ("  Module    : {0} GB @ {1} MHz" -f (Format-GB ([long]$s.Capacity)), $s.ConfiguredClockSpeed)
        }
    } catch { }
} catch {
    Write-Host "  Could not read RAM info: $($_.Exception.Message)" -ForegroundColor Yellow
}
if ($ramBytes -ge 2GB) { $ramOk = $true }
if ($ramOk) {
    if ($ramBytes -ge 4GB) {
        Write-Row "RAM" "$((Format-GB $ramBytes)) GB - good for the x64 install (rec. 4 GB+)" "PASS" "Green"
    } else {
        Write-Row "RAM" "$((Format-GB $ramBytes)) GB - meets the 2 GB minimum for x64 (tight but OK)" "PASS" "Green"
    }
} else {
    Write-Row "RAM" "$((Format-GB $ramBytes)) GB - BELOW the 2 GB minimum for x64. Use x86 or add RAM." "FAIL" "Red"
}

# ---------------------------------------------------------------------------
# Disk
# ---------------------------------------------------------------------------
Write-Host ""
Write-Host "--- Disk (fixed drives) ---"
$diskOk = $false
try {
    $disks = Get-WmiCompat -Class "Win32_LogicalDisk" -Filter "DriveType = 3"
    foreach ($d in $disks) {
        $freeGB  = Format-GB ([long]$d.FreeSpace)
        $sizeGB  = Format-GB ([long]$d.Size)
        Write-Host ("  Drive {0} : {1} GB free of {2} GB" -f $d.DeviceID, $freeGB, $sizeGB)
        if ($d.DeviceID -eq "C:") {
            if ([long]$d.FreeSpace -ge 20GB) {
                $diskOk = $true
                Write-Row "C: free" "$freeGB GB - meets the 20 GB minimum for x64" "PASS" "Green"
            } else {
                Write-Row "C: free" "$freeGB GB - BELOW the 20 GB minimum for x64. Clean up disk." "FAIL" "Red"
            }
        }
    }
} catch {
    Write-Host "  Could not read disk info: $($_.Exception.Message)" -ForegroundColor Yellow
}

# ---------------------------------------------------------------------------
# GPU (report only - almost every card from 2004+ passes)
# ---------------------------------------------------------------------------
Write-Host ""
Write-Host "--- Graphics (report only) ---"
try {
    $gpus = Get-WmiCompat -Class "Win32_VideoController"
    foreach ($g in $gpus) {
        $vram = ""
        if ($g.AdapterRAM -ne $null) { $vram = ", $((Format-GB ([long]$g.AdapterRAM))) GB VRAM" }
        Write-Host "  $($g.Name)$vram  (driver: $($g.DriverVersion))"
    }
    Write-Host "  Requirement: DirectX 9 with WDDM 1.0 driver - almost anything passes." 
} catch {
    Write-Host "  Could not read GPU info: $($_.Exception.Message)" -ForegroundColor Yellow
}

# ---------------------------------------------------------------------------
# Current OS (just for info)
# ---------------------------------------------------------------------------
Write-Host ""
Write-Host "--- Current OS (info) ---"
try {
    $os = Get-WmiCompat -Class "Win32_OperatingSystem"
    $arch = ""
    try { $arch = $os.OSArchitecture } catch { $arch = "" }
    if (-not $arch) {
        if ($env:PROCESSOR_ARCHITECTURE -match "64") { $arch = "64-bit" } else { $arch = "32-bit" }
    }
    Write-Host "  Running now : $($os.Caption) ($arch)"
} catch {
    Write-Host "  Could not read OS info." -ForegroundColor Yellow
}

# ---------------------------------------------------------------------------
# Verdict
# ---------------------------------------------------------------------------
Write-Host ""
Write-Host "=====================================================" -ForegroundColor Cyan
if ($cpu64 -and $cpuOk -and $ramOk -and $diskOk) {
    Write-Host "  VERDICT: READY - this PC can run Windows 7 SP1 x64." -ForegroundColor Green
    Write-Host "  Go ahead and download the ISO with Download-Win7ISO.ps1"
    exit 0
} else {
    Write-Host "  VERDICT: NOT READY - see the FAIL lines above." -ForegroundColor Red
    Write-Host "  x64 needs: 1 GHz x64 CPU, 2 GB RAM, 20 GB free disk."
    Write-Host "  A 32-bit (x86) ISO needs less: 1 GHz CPU, 1 GB RAM, 16 GB disk."
    exit 1
}
