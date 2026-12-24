# Installs the app, opens it from the start menu, uses the sample, restarts it and removes it again.
# Finds texts and buttons the way a screen reader does.
param([Parameter(Mandatory)][string]$Setup)
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Drawing, System.Windows.Forms

$home_folder = "$env:LOCALAPPDATA\Programs\Analytify"
$settings = "$env:LOCALAPPDATA\analytify\settings.json"
$shortcut = "$([Environment]::GetFolderPath('Programs'))\Analytify.lnk"
$entry = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\net.dynv6.analytify"
$script:app = $null

# Keeps a picture and prints it to the log, where it can be seen without a download.
function Save-Picture($name) {
  $area = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $picture = New-Object System.Drawing.Bitmap $area.Width, $area.Height
  $canvas = [System.Drawing.Graphics]::FromImage($picture)
  $canvas.CopyFromScreen($area.Location, [System.Drawing.Point]::Empty, $area.Size)
  $picture.Save("$PWD\out\$name.png", [System.Drawing.Imaging.ImageFormat]::Png)
  $small = New-Object System.Drawing.Bitmap $picture, 650, ([int](650 * $area.Height / $area.Width))
  $memory = New-Object System.IO.MemoryStream
  $small.Save($memory, [System.Drawing.Imaging.ImageFormat]::Jpeg)
  Write-Host "picture $name $([Convert]::ToBase64String($memory.ToArray()))"
}

function Get-Elements {
  $script:app.Refresh()
  if ($script:app.MainWindowHandle -eq 0) { return }
  $window = [System.Windows.Automation.AutomationElement]::FromHandle($script:app.MainWindowHandle)
  $window.FindAll("Descendants", [System.Windows.Automation.Condition]::TrueCondition)
}

function Find-Element($text, $wanted) {
  foreach ($try in 1..30) {
    # Parts of the page can disappear while they are read.
    try { $found = Get-Elements | Where-Object { $_.Current.Name -like "*$text*" -and (& $wanted $_) } | Select-Object -Last 1 }
    catch { $found = $null }
    if ($script:app.HasExited) { throw "The app has ended with code $($script:app.ExitCode)." }
    if ($found) { Write-Host "Found: $text"; return $found }
    Start-Sleep -Seconds 1
  }
  throw "Not on the screen: $text"
}

function Find-Text($text) { [void](Find-Element $text { $true }) }

# The taskbar must not cover the navigation on a small screen.
function Test-Visible($text) {
  $place = (Find-Element $text { param($element) $null -ne (Get-Press $element) }).Current.BoundingRectangle
  $free = [System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea
  if ($place.Bottom -gt $free.Bottom -or $place.Right -gt $free.Right) { throw "Not fully on the screen: $text, $place" }
}

$presses = [ordered]@{ Toggle = [System.Windows.Automation.TogglePattern]; Select = [System.Windows.Automation.SelectionItemPattern]; Invoke = [System.Windows.Automation.InvokePattern] }

function Get-Press($element) {
  $known = $element.GetSupportedPatterns()
  $presses.Keys | Where-Object { $known -contains $presses[$_]::Pattern } | Select-Object -First 1
}

function Press-Button($text) {
  $button = Find-Element $text { param($element) $null -ne (Get-Press $element) }
  $press = Get-Press $button
  $button.GetCurrentPattern($presses[$press]::Pattern).$press()
}

function Install-App {
  $installer = Start-Process $Setup "/S" -PassThru
  if (-not $installer.WaitForExit(240000)) { throw "The installer does not finish." }
  $installer.ExitCode
}

function Start-App {
  Start-Process $shortcut
  foreach ($try in 1..20) {
    $script:app = Get-Process | Where-Object { $_.Path -like "$home_folder\*" } | Select-Object -First 1
    if ($script:app) { return }
    Start-Sleep -Seconds 1
  }
  throw "The start menu does not open the app."
}

function Stop-App {
  [void]$script:app.CloseMainWindow()
  if (-not $script:app.WaitForExit(15000)) { throw "Closing the window does not end the app." }
}

try {
  $code = Install-App
  if ($code -ne 0) { throw "The installer ended with code $code." }
  Get-ChildItem $home_folder -Recurse | Select-Object -First 20 FullName, Length | Out-Host

  $program = (New-Object -ComObject WScript.Shell).CreateShortcut($shortcut).TargetPath
  if ((Get-Item $program).VersionInfo.ProductName -ne "Analytify") { throw "The program does not carry the name of the app." }
  # Programs of kind 3 open a black console window next to the app.
  $bytes = [IO.File]::ReadAllBytes($program)
  $kind = [BitConverter]::ToUInt16($bytes, [BitConverter]::ToInt32($bytes, 0x3c) + 0x5c)
  if ($kind -ne 2) { throw "The program opens a console window." }
  [System.Drawing.Icon]::ExtractAssociatedIcon($program).ToBitmap().Save("$PWD\out\icon.png")

  Start-App
  Press-Button "Try it with sample data"
  Find-Text "Aurora, Slowly"
  if ($script:app.MainWindowTitle -ne "Analytify") { throw "The window is called '$($script:app.MainWindowTitle)'." }
  Test-Visible "History"
  Save-Picture "windows"

  # A setting survives a restart.
  Press-Button "Settings"
  Press-Button "Appearance"
  Press-Button "Deutsch"
  Find-Text "Sprache"
  Stop-App
  if (-not (Test-Path $settings)) { throw "The settings are not saved." }
  Start-App
  Find-Text "Mit Beispieldaten ausprobieren"
  Save-Picture "windows-restart"

  # An update says that the app is open instead of stopping halfway, and keeps the settings.
  if ((Install-App) -ne 2) { throw "The installer does not notice the open app." }
  Stop-App
  if ((Install-App) -ne 0) { throw "The app can't be updated." }
  Start-App
  Find-Text "Mit Beispieldaten ausprobieren"
  Stop-App

  $remover = Start-Process "$home_folder\uninstall.exe" "/S" -PassThru
  [void]$remover.WaitForExit(60000)
  foreach ($try in 1..30) {
    if (-not (Test-Path $program)) { break }
    Start-Sleep -Seconds 1
  }
  if ((Test-Path $program) -or (Test-Path $shortcut) -or (Test-Path $entry)) { throw "Removing the app leaves parts behind." }
  if (-not (Test-Path $settings)) { throw "Removing the app deletes the settings, so an update would too." }
} catch {
  Write-Host "::error::$_"
  Write-Host $_.ScriptStackTrace
  Save-Picture "windows-last"
  if ($script:app -and -not $script:app.HasExited) {
    Write-Host "Texts on the screen:"
    Get-Elements | ForEach-Object { $_.Current.Name } | Where-Object { $_ } | Select-Object -First 60 | Out-Host
  }
  Get-WinEvent -FilterHashtable @{ LogName = "Application"; Level = 2 } -MaxEvents 5 -ErrorAction SilentlyContinue | Format-List TimeCreated, Message | Out-Host
  exit 1
}
