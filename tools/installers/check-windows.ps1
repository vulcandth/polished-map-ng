# Test the installer only on a clean, disposable Windows runner.
param([Parameter(Mandatory)][string]$OutputDirectory)
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') {
    throw 'This test needs a clean GitHub-hosted runner'
}
$installers = @(Get-ChildItem -LiteralPath $OutputDirectory -Filter '*-windows-x64-setup.exe' -File)
if ($installers.Count -ne 1) { throw 'Expected one Windows installer' }
$setup = $installers[0].FullName
$zip = $setup -replace '-setup\.exe$', '.zip'
$folder = Join-Path $env:LOCALAPPDATA 'Programs\Polished Map NG'
$shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'Polished Map NG.lnk'
$desktop = Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) 'Polished Map NG.lnk'
$registration = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\io.github.vulcandth.polished-map-ng_is1'
foreach ($path in $folder, $shortcut, $desktop, $registration) {
    if (Test-Path -LiteralPath $path) { throw "Already present before the installer test: $path" }
}
function Invoke-InstallerTestStep([string]$File, [string]$Extra = '') {
    $arguments = "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- $Extra"
    $process = Start-Process -FilePath $File -ArgumentList $arguments -WindowStyle Hidden -PassThru -Wait
    if ($process.ExitCode -ne 0) { throw "Installer command failed ($($process.ExitCode))" }
}
function Assert-EditorShortcut([string]$Link) {
    if (-not (Test-Path -LiteralPath $Link)) { throw "Missing shortcut: $Link" }
    $target = (New-Object -ComObject WScript.Shell).CreateShortcut($Link).TargetPath
    if ($target -ne (Join-Path $folder 'polished-map-ng.exe')) { throw "Unexpected shortcut target: $target" }
}
$extract = Join-Path $env:RUNNER_TEMP 'ng-portable'
Expand-Archive -LiteralPath $zip -DestinationPath $extract
$portable = Join-Path $extract 'polished-map-ng'
$info = Get-Content -LiteralPath (Join-Path $portable 'BUILD-INFO.json') -Raw -Encoding utf8 | ConvertFrom-Json
$version = $info.version
$displayVersion = $version
if ($info.development) {
    $version += '-dev'
    $displayVersion = "${version}-$($info.commit.Substring(0, 8))"
}
$editor = (Get-Item -LiteralPath (Join-Path $portable 'polished-map-ng.exe')).VersionInfo
if ($editor.ProductVersion -cne $version -or $editor.FileVersion -cne $version -or
    $editor.IsPreRelease -ne $info.development) {
    throw 'The Windows executable version or prerelease flag differs from BUILD-INFO.json'
}
$sentinel = Join-Path $folder 'user-file.txt'
Invoke-InstallerTestStep $setup
Assert-EditorShortcut $shortcut
if (Test-Path -LiteralPath $desktop) { throw 'Desktop shortcut should be opt-in' }
if (-not (Test-Path -LiteralPath $registration)) { throw 'Missing per-user uninstaller' }
if ((Get-ItemPropertyValue -LiteralPath $registration -Name DisplayVersion) -cne $displayVersion) {
    throw 'The installed version differs from BUILD-INFO.json'
}
Set-Content -LiteralPath $sentinel -Value 'preserve me' -Encoding utf8
Invoke-InstallerTestStep $setup '/TASKS=desktopicon'
Assert-EditorShortcut $desktop
foreach ($file in Get-ChildItem -LiteralPath $portable -File -Recurse -Force) {
    $relative = [IO.Path]::GetRelativePath($portable, $file.FullName)
    $installed = Join-Path $folder $relative
    if ((Get-FileHash -LiteralPath $installed).Hash -ne (Get-FileHash -LiteralPath $file.FullName).Hash) {
        throw "Installed file differs from the ZIP: $relative"
    }
}
& (Join-Path $folder 'polished-map.exe') --help
if ($LASTEXITCODE) { throw 'Installed CLI failed' }
Invoke-InstallerTestStep (Join-Path $folder 'unins000.exe')
foreach ($path in $shortcut, $desktop, $registration) {
    if (Test-Path -LiteralPath $path) { throw "Not uninstalled: $path" }
}
if ((Get-Content -LiteralPath $sentinel -Encoding utf8) -ne 'preserve me') {
    throw 'Uninstall changed a file it did not install'
}
$other = Get-ChildItem -LiteralPath $folder -Recurse -File -Force | Where-Object { $_.FullName -ne $sentinel }
if ($other) { throw "Uninstall left package files behind: $other" }
