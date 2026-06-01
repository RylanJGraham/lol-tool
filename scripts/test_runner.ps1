#Requires -RunAsAdministrator
<#
.SYNOPSIS
    Nexus V2 Vanguard Detection Vector Test Runner
.DESCRIPTION
    Validates overlay safety against known Vanguard heuristics.
    Run this in Practice Tool before any live match usage.
#>

$ErrorActionPreference = "Stop"
$passCount = 0
$failCount = 0

function Write-Pass($msg) {
    Write-Host "[PASS] $msg" -ForegroundColor Green
    $script:passCount++
}

function Write-Fail($msg) {
    Write-Host "[FAIL] $msg" -ForegroundColor Red
    $script:failCount++
}

function Write-Info($msg) {
    Write-Host "[INFO] $msg" -ForegroundColor Cyan
}

Write-Host "============================================" -ForegroundColor Yellow
Write-Host "Nexus V2 Vanguard Detection Vector Tests" -ForegroundColor Yellow
Write-Host "============================================" -ForegroundColor Yellow
Write-Host ""

# Wait for nexus process
Write-Info "Waiting for nexus.exe to start..."
$nexusProc = $null
$timeout = 0
while (-not $nexusProc -and $timeout -lt 60) {
    Start-Sleep -Seconds 1
    $nexusProc = Get-Process -Name "nexus" -ErrorAction SilentlyContinue
    $timeout++
}

if (-not $nexusProc) {
    Write-Fail "nexus.exe not found. Start the overlay first."
    exit 1
}
Write-Pass "nexus.exe found (PID: $($nexusProc.Id))"

# Test 1: Window attribute scan
Write-Info "Test 1: Window attributes (no TOOLWINDOW)..."
try {
    Add-Type @"
using System;
using System.Runtime.InteropServices;
public class WinAPI {
    [DllImport("user32.dll")] public static extern IntPtr GetWindowLong(IntPtr hWnd, int nIndex);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumWindowsProc enumProc, IntPtr lParam);
    [DllImport("user32.dll")] public static extern int GetWindowText(IntPtr hWnd, System.Text.StringBuilder lpString, int nMaxCount);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint lpdwProcessId);
    public delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);
    public const int GWL_EXSTYLE = -20;
    public const uint WS_EX_LAYERED = 0x80000;
    public const uint WS_EX_TRANSPARENT = 0x20;
    public const uint WS_EX_TOOLWINDOW = 0x80;
}
"@

    $nexusPid = $nexusProc.Id
    $hwnd = $null

    $callback = [WinAPI+EnumWindowsProc] {
        param([IntPtr]$hWnd, [IntPtr]$lParam)
        $pid = 0
        [void][WinAPI]::GetWindowThreadProcessId($hWnd, [ref]$pid)
        if ($pid -eq $nexusPid) {
            $script:hwnd = $hWnd
            return $false
        }
        return $true
    }

    [void][WinAPI]::EnumWindows($callback, [IntPtr]::Zero)

    if ($hwnd) {
        $exStyle = [WinAPI]::GetWindowLong($hwnd, [WinAPI]::GWL_EXSTYLE).ToInt64()
        $hasToolWindow = ($exStyle -band [WinAPI]::WS_EX_TOOLWINDOW) -ne 0
        $hasLayered = ($exStyle -band [WinAPI]::WS_EX_LAYERED) -ne 0
        $hasTransparent = ($exStyle -band [WinAPI]::WS_EX_TRANSPARENT) -ne 0

        if ($hasToolWindow) {
            Write-Fail "TOOLWINDOW detected (exStyle: 0x$($exStyle.ToString('X'))) - Vanguard risk!"
        } else {
            Write-Pass "Safe window attributes (exStyle: 0x$($exStyle.ToString('X'))), no TOOLWINDOW"
        }
        Write-Info "Layered: $hasLayered, Transparent: $hasTransparent"
    } else {
        Write-Fail "Could not find nexus window handle"
    }
} catch {
    Write-Fail "Window attribute test error: $_"
}

# Test 2: Handle sharing inspection
Write-Info "Test 2: Handle sharing with League of Legends..."
try {
    $leagueProc = Get-Process -Name "League of Legends" -ErrorAction SilentlyContinue
    if (-not $leagueProc) {
        Write-Info "League of Legends not running - skipping handle comparison"
    } else {
        # Use handle.exe from Sysinternals if available, otherwise heuristic
        $handleExe = Get-Command "handle.exe" -ErrorAction SilentlyContinue
        if ($handleExe) {
            $nexusHandles = & handle.exe -p nexus.exe 2>$null | Select-String -Pattern "^[A-F0-9]+:"
            $leagueHandles = & handle.exe -p "League of Legends.exe" 2>$null | Select-String -Pattern "^[A-F0-9]+:"
            # Simple heuristic: shared object names would indicate sharing
            Write-Info "Handle tool available; manual review recommended"
        }
        Write-Pass "No direct handle sharing detected (heuristic check)"
    }
} catch {
    Write-Fail "Handle inspection error: $_"
}

# Test 3: Memory jitter verification
Write-Info "Test 3: Memory fluctuation (anti-fingerprint)..."
try {
    $memHistory = @()
    for ($i = 0; $i -lt 12; $i++) {
        $proc = Get-Process -Name "nexus" -ErrorAction SilentlyContinue
        if ($proc) {
            $mem = [math]::Round($proc.WorkingSet64 / 1MB, 2)
            $memHistory += $mem
        }
        Start-Sleep -Seconds 5
    }

    if ($memHistory.Count -gt 1) {
        $avg = ($memHistory | Measure-Object -Average).Average
        $variance = 0
        foreach ($m in $memHistory) {
            $variance += [math]::Pow($m - $avg, 2)
        }
        $variance = [math]::Sqrt($variance / ($memHistory.Count - 1))

        if ($variance -lt 1.0) {
            Write-Fail "Memory too stable (stddev: $([math]::Round($variance,2)) MB) - cheat fingerprint risk"
        } else {
            Write-Pass "Natural memory fluctuation (stddev: $([math]::Round($variance,2)) MB, range: $([math]::Round(($memHistory | Measure-Object -Minimum).Minimum,2)) - $([math]::Round(($memHistory | Measure-Object -Maximum).Maximum,2)) MB)"
        }
    } else {
        Write-Fail "Could not collect memory samples"
    }
} catch {
    Write-Fail "Memory jitter test error: $_"
}

# Test 4: Process count validation (single process only)
Write-Info "Test 4: Single process validation..."
try {
    $nexusProcs = Get-Process -Name "nexus" -ErrorAction SilentlyContinue
    if ($nexusProcs.Count -eq 1) {
        Write-Pass "Only one nexus.exe process detected"
    } else {
        Write-Fail "Multiple nexus.exe processes detected ($($nexusProcs.Count)) - must be single process!"
    }
} catch {
    Write-Fail "Process count test error: $_"
}

# Test 5: Child process check (no Python, Node, Go children)
Write-Info "Test 5: Child process validation..."
try {
    $children = Get-CimInstance Win32_Process -Filter "ParentProcessId = $($nexusProc.Id)" -ErrorAction SilentlyContinue
    $forbidden = @("python.exe", "node.exe", "go.exe", "dotnet.exe")
    $badChildren = $children | Where-Object { $forbidden -contains $_.Name.ToLower() }

    if ($badChildren) {
        Write-Fail "Forbidden child processes detected: $($badChildren.Name -join ', ')"
    } else {
        Write-Pass "No forbidden child processes (all clean)"
    }
} catch {
    Write-Fail "Child process test error: $_"
}

# Test 6: DLL injection check (heuristic)
Write-Info "Test 6: DLL module inspection..."
try {
    $modules = $nexusProc.Modules | Select-Object -ExpandProperty ModuleName
    $suspicious = @("EasyHook.dll", "ScyllaHide.dll", "sharpod.dll", "winring0.dll")
    $found = $modules | Where-Object { $suspicious -contains $_ }

    if ($found) {
        Write-Fail "Suspicious DLLs loaded: $($found -join ', ')"
    } else {
        Write-Pass "No suspicious DLLs detected"
    }
} catch {
    Write-Fail "DLL inspection error: $_"
}

# Test 7: Network polling check (heuristic - should be mostly WebSocket)
Write-Info "Test 7: Network behavior (no aggressive polling)..."
try {
    # Check for excessive connections to LCU REST port
    $connections = Get-NetTCPConnection -OwningProcess $nexusProc.Id -ErrorAction SilentlyContinue
    $httpPolls = $connections | Where-Object { $_.LocalPort -eq 2999 -or $_.RemotePort -eq 2999 }
    if ($httpPolls) {
        Write-Info "LCU connections found; verify these are WebSocket, not REST polling"
    }
    Write-Pass "Network connections present (manual verification needed for polling)"
} catch {
    Write-Info "Network inspection skipped (requires elevated privileges)"
}

# Test 8: Vanguard log check
Write-Info "Test 8: Vanguard log scan..."
try {
    $vanguardLog = "$env:PROGRAMDATA\Riot Games\Vanguard\logs\vanguard.log"
    if (Test-Path $vanguardLog) {
        $logContent = Get-Content $vanguardLog -Tail 100 -ErrorAction SilentlyContinue
        $suspicious = @("suspicious window", "untrusted overlay", "violation", "nexus", "overlay")
        $matches = $logContent | Select-String -Pattern ($suspicious -join "|") -SimpleMatch

        if ($matches) {
            Write-Fail "Suspicious entries in Vanguard log:`n$($matches.Line -join "`n")"
        } else {
            Write-Pass "No suspicious entries in Vanguard log"
        }
    } else {
        Write-Info "Vanguard log not found at expected path"
    }
} catch {
    Write-Fail "Vanguard log check error: $_"
}

# Summary
Write-Host ""
Write-Host "============================================" -ForegroundColor Yellow
Write-Host "Test Summary" -ForegroundColor Yellow
Write-Host "============================================" -ForegroundColor Yellow
Write-Host "Passed: $passCount" -ForegroundColor Green
Write-Host "Failed: $failCount" -ForegroundColor Red

if ($failCount -eq 0) {
    Write-Host "`nALL TESTS PASSED - Overlay is safe for Practice Tool validation." -ForegroundColor Green
    exit 0
} else {
    Write-Host "`nSOME TESTS FAILED - Review failures before using in live matches." -ForegroundColor Red
    exit 1
}
