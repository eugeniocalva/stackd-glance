# NFR-001 and NFR-002: what the finished app costs while nothing is shown. Fails above 0.5% of one core or 50 MB.
param([string]$Exe = "$PSScriptRoot\..\src-tauri\target\release\stackd-glance.exe", [int]$Seconds = 60)
$dir = "$env:APPDATA\com.stackd.glance"
if (-not (Test-Path "$dir\settings.json")) { # without it, the first start would open the settings
  New-Item -ItemType Directory -Force $dir | Out-Null
  '{"every_min":60}' | Out-File "$dir\settings.json" -Encoding ascii
}
$app = Start-Process $Exe -PassThru
Start-Sleep 5; $app.Refresh(); $before = $app.TotalProcessorTime.TotalMilliseconds
Start-Sleep $Seconds; $app.Refresh(); $after = $app.TotalProcessorTime.TotalMilliseconds
$percent = ($after - $before) / ($Seconds * 10); $memory = $app.WorkingSet64 / 1MB
"$(if ($percent -lt 0.5) { 'yes' } else { 'NO ' })  {0:N2}% of one core" -f $percent
"$(if ($memory -lt 50) { 'yes' } else { 'NO ' })  {0:N0} MB held, {1:N0} MB of it its own" -f $memory, ($app.PrivateMemorySize64 / 1MB)
Stop-Process $app -Confirm:$false
if ($percent -ge 0.5 -or $memory -ge 50) { exit 1 }
