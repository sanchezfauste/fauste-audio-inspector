# Tries the installer in dist/: installs it, reads a file with the command,
# opens the window, and removes it. Before that, it updates and removes it in a
# folder of the person's choice. For a machine that can be thrown away, after
# scripts/package/windows.sh and with light in the path.
#
#   pwsh scripts/package/try-windows.ps1
$ErrorActionPreference = 'Stop'

$root = Resolve-Path "$PSScriptRoot/../.."
$msi = (Get-ChildItem "$root/dist/*.msi" | Select-Object -First 1).FullName
$sample = "$root/crates/fi-decode/tests/fixtures/tone16.flac"
$folder = "$env:LOCALAPPDATA\Programs\Fauste Audio Inspector"
$apps = 'HKCU:\Software\Classes\Applications\fauste-audio-inspector.exe'

function Installer($action, $msi, $more) {
    $log = "$env:TEMP\installer.log"
    $done = Start-Process msiexec -Wait -PassThru -ArgumentList (@($action, "`"$msi`"", '/qn', '/l*v', "`"$log`"") + $more)
    if ($done.ExitCode -ne 0) {
        Get-Content $log -Tail 60
        throw "msiexec $action ended with $($done.ExitCode)"
    }
}
function PathOfPerson { [Environment]::GetEnvironmentVariable('Path', 'User') }

# What is installed besides the folder of the program.
function Gone($folder) {
    if (Test-Path $folder) { Get-ChildItem -Recurse $folder; throw 'files stayed behind' }
    if ((PathOfPerson).Contains($folder)) { throw 'it stayed in the path' }
    if (Test-Path $apps) { throw 'it is still offered to open files' }
    if (Test-Path 'HKCU:\Software\Fauste Audio Inspector') { throw 'it stayed in the registry' }
}

# Linked again, it is another build of the same version: an update.
$update = "$env:TEMP\update.msi"
light -nologo -ext WixUIExtension -spdb -out $update "$root\dist\staging\main.wixobj"
if ($LASTEXITCODE -ne 0) { throw 'the update could not be built' }
$chosen = "$env:USERPROFILE\My programs\Inspector"
Installer '/i' $msi @("APPLICATIONFOLDER=`"$chosen`"")
if (-not (Test-Path "$chosen\fauste-inspect.exe")) { throw 'it is not in the chosen folder' }
Installer '/i' $update
if (Test-Path $folder) { throw 'the update left the chosen folder' }
if (-not (Test-Path "$chosen\fauste-inspect.exe")) { throw 'the update is not in the chosen folder' }
if (-not (PathOfPerson).Contains($chosen)) { throw 'the update is not in the path' }
Installer '/x' $update
Gone $chosen

Installer '/i' $msi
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

# The machine has no graphics driver: OpenGL drawn by the processor stands in.
$mesa = '26.3.3'
$archive = "$env:TEMP\mesa.7z"
Invoke-WebRequest "https://github.com/pal1000/mesa-dist-win/releases/download/$mesa/mesa3d-$mesa-release-msvc.7z" -OutFile $archive
if ((Get-FileHash $archive).Hash -ne '13e1eac06eae95235d9fc539479e76249aae620073db2a9f3724c25a4d92f48c') { throw 'not the expected Mesa' }
$drivers = 'opengl32.dll', 'libgallium_wgl.dll'
7z e $archive "-o$folder" -y ($drivers | ForEach-Object { "x64\$_" }) | Out-Null
$env:GALLIUM_DRIVER = 'llvmpipe'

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
$drivers | ForEach-Object { Remove-Item "$folder\$_" }

Installer '/x' $msi
Gone $folder
'the installer works'
