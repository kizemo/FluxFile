$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes

$proc = Get-Process -Name 'alpha-file-manager' -ErrorAction SilentlyContinue | Select-Object -First 1
if (-not $proc) { Write-Output 'NO_PROCESS'; exit 1 }
Write-Output ("PID=" + $proc.Id)

$root = [System.Windows.Automation.AutomationElement]::RootElement
$pidCond = New-Object System.Windows.Automation.PropertyCondition(
  [System.Windows.Automation.AutomationElement]::ProcessIdProperty, $proc.Id)
$wins = $root.FindAll([System.Windows.Automation.TreeScope]::Children, $pidCond)
Write-Output ("WINDOWS=" + $wins.Count)

$buttonCond = New-Object System.Windows.Automation.PropertyCondition(
  [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
  [System.Windows.Automation.ControlType]::Button)

foreach ($w in $wins) {
  Write-Output ("WINDOW: name='" + $w.Current.Name + "' rect=" + $w.Current.BoundingRectangle)
  $btns = $w.FindAll([System.Windows.Automation.TreeScope]::Descendants, $buttonCond)
  Write-Output ("  BUTTONS=" + $btns.Count)
  foreach ($b in $btns) {
    $r = $b.Current.BoundingRectangle
    Write-Output ("  BTN name='" + $b.Current.Name + "' rect=" + $r + " off=" + $b.Current.IsOffscreen)
  }
}
