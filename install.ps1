# Baut AirTooth, richtet Autostart und Verknüpfung ein und startet es.
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
# Im Release-ZIP liegt die fertige exe neben dem Skript, sonst wird aus dem Quellcode gebaut.
$prebuilt = Test-Path "$root\AirTooth.exe"
if (-not $prebuilt) {
    $cargo = (Get-Command cargo -ErrorAction SilentlyContinue).Source
    if (-not $cargo) { $cargo = "$env:USERPROFILE\.cargo\bin\cargo.exe" }
    Push-Location "$root\rust"
    try { & $cargo build --release; if ($LASTEXITCODE) { throw 'Bau fehlgeschlagen' } }
    finally { Pop-Location }
}

# Laufende Version beenden, sonst ist die Programmdatei gesperrt
Stop-ScheduledTask 'AirTooth' -ErrorAction SilentlyContinue
Get-Process AirTooth -ErrorAction SilentlyContinue | Stop-Process -Force
Start-Sleep 2

if ($prebuilt) {
    $dir = $root
    $exe = "$dir\AirTooth.exe"
    Unblock-File $exe
} else {
    $dir = "$root\tray"
    $exe = "$dir\AirTooth.exe"
    New-Item -ItemType Directory -Force $dir | Out-Null
    Copy-Item "$root\rust\target\release\AirTooth.exe" $exe -Force
}
$icon = if ($prebuilt) { "$exe,0" } else { "$dir\app.ico,0" }
if (-not $prebuilt) { Copy-Item "$root\rust\icons\app.ico" "$dir\app.ico" -Force }

$user = "$env:USERDOMAIN\$env:USERNAME"
$settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit 0 -RestartCount 3 -RestartInterval (New-TimeSpan -Minutes 1) -MultipleInstances IgnoreNew -Priority 4
Register-ScheduledTask -TaskName 'AirTooth' -Force -Settings $settings `
    -Action (New-ScheduledTaskAction -Execute $exe -WorkingDirectory $dir) `
    -Trigger (New-ScheduledTaskTrigger -AtLogOn -User $user) `
    -Principal (New-ScheduledTaskPrincipal -UserId $user -LogonType Interactive -RunLevel Limited) | Out-Null

$link = (New-Object -ComObject WScript.Shell).CreateShortcut((Join-Path ([Environment]::GetFolderPath('Desktop')) 'AirTooth.lnk'))
$link.TargetPath = $exe
$link.WorkingDirectory = $dir
$link.IconLocation = $icon
$link.Save()

if (-not (Test-Path "$root\airplay\uxplay-windows.exe")) {
    Write-Warning 'AirPlay fehlt noch: uxplay-windows in den Ordner "airplay" entpacken (siehe README). Bluetooth geht schon.'
}
Start-ScheduledTask 'AirTooth'
'AirTooth läuft.'
