# Tries the installer in dist/: installs it, reads a file with the command,
# opens the window, and removes it. For a machine that can be thrown away.
#
#   pwsh scripts/package/try-windows.ps1
$ErrorActionPreference = 'Stop'

$root = Resolve-Path "$PSScriptRoot/../.."
$msi = (Get-ChildItem "$root/dist/*.msi" | Select-Object -First 1).FullName
$sample = "$root/crates/fi-decode/tests/fixtures/tone16.flac"
$folder = "$env:LOCALAPPDATA\Programs\Fauste Audio Inspector"
$apps = 'HKCU:\Software\Classes\Applications\fauste-audio-inspector.exe'

function Installer($action) {
    $log = "$env:TEMP\installer.log"
    $done = Start-Process msiexec -Wait -PassThru -ArgumentList $action, "`"$msi`"", '/qn', '/l*v', "`"$log`""
    if ($done.ExitCode -ne 0) {
        Get-Content $log -Tail 60
        throw "msiexec $action ended with $($done.ExitCode)"
    }
}
function PathOfPerson { [Environment]::GetEnvironmentVariable('Path', 'User') }

Installer '/i'
foreach ($file in 'fauste-audio-inspector.exe', 'fauste-inspect.exe', 'LICENSE', 'licenses\THIRD-PARTY.html') {
    if (-not (Test-Path "$folder\$file")) { throw "$file was not installed" }
}
if (-not (PathOfPerson).Contains($folder)) { throw 'the command is not in the path' }
if (-not (Test-Path $apps)) { throw 'it is not offered to open files' }
foreach ($program in 'fauste-audio-inspector.exe', 'fauste-inspect.exe') {
    $text = [Text.Encoding]::Latin1.GetString([IO.File]::ReadAllBytes("$folder\$program"))
    if ($text -match '(?i)vcruntime140') { throw "$program needs the Visual C++ redistributable" }
}

$said = & "$folder\fauste-inspect.exe" --lang en $sample | Out-String
$said
if ($said -notmatch 'Intact') { throw 'the command did not read the file' }

$env:FAUSTE_INSPECTOR_HOME = "$env:TEMP\inspector-home"
$window = Start-Process "$folder\fauste-audio-inspector.exe" -ArgumentList "`"$sample`"" -PassThru
foreach ($i in 1..40) {
    Start-Sleep -Milliseconds 500
    $window.Refresh()
    if ($window.HasExited -or $window.MainWindowTitle) { break }
}
Start-Sleep 3
if ($window.HasExited) {
    Get-ChildItem "$env:FAUSTE_INSPECTOR_HOME\logs" | Get-Content
    throw 'the window closed by itself'
}
"the window: $($window.MainWindowTitle)"
if ($window.MainWindowTitle -ne 'Fauste Audio Inspector') { throw 'the window did not open' }
Stop-Process $window
$window.WaitForExit()

Installer '/x'
if (Test-Path $folder) { Get-ChildItem -Recurse $folder; throw 'files stayed behind' }
if ((PathOfPerson).Contains($folder)) { throw 'it stayed in the path' }
if (Test-Path $apps) { throw 'it is still offered to open files' }
'the installer works'
