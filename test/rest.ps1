# NFR-001 and NFR-002: what the finished app costs while nothing is shown. Fails above 0.5% of one core or 50 MB.
# Then it starts the app a second time: the first must answer with its panel, or we measured an app that was stuck.
# -Quiet leaves that out, for a computer somebody is using.
param([string]$Exe = "$PSScriptRoot\..\src-tauri\target\release\stackd-glance.exe", [int]$Seconds = 60, [switch]$Quiet)
Add-Type -Namespace Win -Name Rest -MemberDefinition @'
[DllImport("kernel32.dll")] public static extern bool QueryProcessCycleTime(IntPtr process, out ulong cycles);
[DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
[DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, int[] r);
[DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint id);
[DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowEx(IntPtr parent, IntPtr after, string kind, string title);
'@
$script:bad = 0
function Check($name, $ok) { "$(if ($ok) { 'yes' } else { 'NO ' })  $name"; if (-not $ok) { $script:bad = 1 } }
# Processor cycles, because Windows' ordinary times count in steps of 16 ms and miss work as short as ours.
function Cycles { $c = [uint64]0; [void][Win.Rest]::QueryProcessCycleTime($app.Handle, [ref]$c); $c }
function Panel {
  $h = [IntPtr]::Zero
  while (($h = [Win.Rest]::FindWindowEx([IntPtr]::Zero, $h, [NullString]::Value, "Stack'd Glance")) -ne [IntPtr]::Zero) {
    $owner = 0; [void][Win.Rest]::GetWindowThreadProcessId($h, [ref]$owner)
    $r = New-Object int[] 4; [void][Win.Rest]::GetWindowRect($h, $r)
    if ($owner -eq $app.Id -and [Win.Rest]::IsWindowVisible($h) -and ($r[2] - $r[0]) -gt 200 -and ($r[2] - $r[0]) -lt 700) { return $r }
  }
}

$dir = "$env:APPDATA\com.stackd.glance"
$new = -not (Test-Path "$dir\settings.json")
if ($new) { # without it, the first start would open the settings
  New-Item -ItemType Directory -Force $dir | Out-Null
  '{"every_min":60}' | Out-File "$dir\settings.json" -Encoding ascii
}
$hz = 1e6 * (Get-ItemProperty 'HKLM:\HARDWARE\DESCRIPTION\System\CentralProcessor\0').'~MHz'
$app = Start-Process $Exe -PassThru
Start-Sleep 5
$clock = [Diagnostics.Stopwatch]::StartNew(); $before = Cycles
Start-Sleep $Seconds
$used = (Cycles) - $before; $percent = 100 * $used / $hz / $clock.Elapsed.TotalSeconds
$app.Refresh()
Check ('{0:N3}% of one core ({1:N0} million cycles in {2:N0} s)' -f $percent, ($used / 1e6), $clock.Elapsed.TotalSeconds) ($used -gt 0 -and $percent -lt 0.5)
Check ('{0:N0} MB held, {1:N0} MB of it its own' -f ($app.WorkingSet64 / 1MB), ($app.PrivateMemorySize64 / 1MB)) ($app.WorkingSet64 -gt 0 -and $app.WorkingSet64 -lt 50MB)
if (-not $Quiet) {
  Start-Process $Exe
  for ($i = 0; $i -lt 200 -and -not ($r = Panel); $i++) { Start-Sleep -Milliseconds 100 }
  Check "a second start opens the panel of the first: $($r -join ', ')" ($null -ne $r)
}
Stop-Process $app -Confirm:$false
if ($new) { Start-Sleep 1; Remove-Item "$dir\settings.json", "$dir\statistics.json" -ErrorAction SilentlyContinue }
exit $script:bad
