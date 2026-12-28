# The runner's preinstalled Inno Setup version can change. Use the upstream
# release asset digest and isolate the compiler from the files being shipped.
$ErrorActionPreference = 'Stop'
$filename = 'innosetup-7.1.1-x64.exe'
$download = Join-Path $env:RUNNER_TEMP $filename
$destination = Join-Path $env:RUNNER_TEMP 'ng-inno-setup'
Invoke-WebRequest -Uri "https://github.com/jrsoftware/issrc/releases/download/is-7_1_1/$filename" -OutFile $download
$expected = '8a5a6711c3766a6e5fb74f280ba0e3551e719ce94538d901fdbd1f8f9920b3f0'
if ((Get-FileHash -Algorithm SHA256 -LiteralPath $download).Hash -ne $expected) {
    throw 'Inno Setup compiler digest mismatch'
}
$options = '/CURRENTUSER /VERYSILENT /SP- /SUPPRESSMSGBOXES /NORESTART /DIR="{0}"' -f $destination
$process = Start-Process -FilePath $download -ArgumentList $options -Wait -WindowStyle Hidden -PassThru
$compiler = Join-Path $destination 'ISCC.exe'
if ($process.ExitCode -ne 0 -or -not (Test-Path -LiteralPath $compiler -PathType Leaf)) {
    throw "Failed to prepare the installer compiler ($($process.ExitCode))"
}
Add-Content -LiteralPath $env:GITHUB_ENV -Value "NG_ISCC=$compiler" -Encoding utf8
