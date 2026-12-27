# REQ-003: the card takes clicks but never the keyboard. A text field of our own has the keyboard, the card comes,
# a real click presses "Skip", and typing must still land in the field. Moves the mouse: for GitHub's computers.
param([string]$Exe = "$PSScriptRoot\..\src-tauri\target\debug\stackd-glance.exe", [string]$Dir = "$env:TEMP\glance-check")
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -Namespace Win -Name Api -MemberDefinition @'
[DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
[DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
[DllImport("user32.dll")] public static extern void mouse_event(uint flags, int x, int y, uint data, IntPtr extra);
[DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, int[] r);
[DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
[DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint id);
[DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowEx(IntPtr parent, IntPtr after, string kind, string title);
'@
[void][Win.Api]::SetProcessDPIAware()
$script:bad = 0
function Check($name, $ok) { "$(if ($ok) { 'yes' } else { 'NO ' })  $name"; if (-not $ok) { $script:bad = 1 } }
function Wait($ms) { $end = (Get-Date).AddMilliseconds($ms); while ((Get-Date) -lt $end) { [Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 10 } }
function Click($x, $y) {
  [Windows.Forms.Cursor]::Position = New-Object Drawing.Point $x, $y; Wait 150
  [Win.Api]::mouse_event(2, 0, 0, 0, [IntPtr]::Zero); Wait 50; [Win.Api]::mouse_event(4, 0, 0, 0, [IntPtr]::Zero); Wait 150
}
function Keyboard($name) {
  $front = [Win.Api]::GetForegroundWindow(); $owner = 0; [void][Win.Api]::GetWindowThreadProcessId($front, [ref]$owner)
  Check "$name (in front: $((Get-Process -Id $owner -ErrorAction SilentlyContinue).ProcessName))" ($form.Handle -eq $front)
}
# Our visible window with the size of a card. The glow is larger.
function Card($id) {
  $h = [IntPtr]::Zero
  while (($h = [Win.Api]::FindWindowEx([IntPtr]::Zero, $h, [NullString]::Value, "Stack'd Glance")) -ne [IntPtr]::Zero) {
    $owner = 0; [void][Win.Api]::GetWindowThreadProcessId($h, [ref]$owner)
    $r = New-Object int[] 4; [void][Win.Api]::GetWindowRect($h, $r)
    if ($owner -eq $id -and [Win.Api]::IsWindowVisible($h) -and ($r[3] - $r[1]) -lt 400) { return $r }
  }
}
Remove-Item $Dir -Recurse -ErrorAction SilentlyContinue; New-Item -ItemType Directory $Dir | Out-Null
$env:GLANCE_DIR = $Dir; $env:GLANCE_RAW = "$Dir\raw.json"; $env:GLANCE_SHOW = 'card'
'{"idle":0}' | Out-File $env:GLANCE_RAW -Encoding ascii
'{"every_min":20}' | Out-File "$Dir\settings.json" -Encoding ascii

$form = New-Object Windows.Forms.Form -Property @{ Text = 'Check'; Size = '420,160'; StartPosition = 'CenterScreen'; TopMost = $true }
$field = New-Object Windows.Forms.TextBox -Property @{ Dock = 'Top' }
$form.Controls.Add($field); $form.Show(); Wait 300
$at = $field.PointToScreen((New-Object Drawing.Point 60, 8)); Click $at.X $at.Y
Keyboard 'our field has the keyboard'

# Without its own console window: only test builds have one, and it would take the keyboard.
$app = Start-Process $Exe -PassThru -NoNewWindow
for ($i = 0; $i -lt 200 -and -not ($r = Card $app.Id); $i++) { Wait 100 }
Check "the card comes: $($r -join ', ')" ($null -ne $r)
if ($r) {
  Wait 1000
  Keyboard 'the keyboard stays when the card comes'
  Click ([int](($r[0] + $r[2]) / 2)) ([int]($r[3] - 38 * ($r[2] - $r[0]) / 320)); Wait 500
  Check 'the click skips the break' ([string](Get-Content "$Dir\statistics.json" -Raw -ErrorAction SilentlyContinue) -match '"skipped": 1')
  Keyboard 'the keyboard stays after the click'
  [Windows.Forms.SendKeys]::SendWait('abc'); Wait 200
  Check 'typing still lands in our field' ($field.Text -eq 'abc')
}
$form.Close(); Stop-Process $app -Confirm:$false
exit $script:bad
