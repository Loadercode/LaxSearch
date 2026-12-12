# Build from an x64 Developer PowerShell with Rust stable MSVC, Windows SDK and NSIS.
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot
$target = 'x86_64-pc-windows-msvc'
if (-not (Get-Command rc.exe -ErrorAction SilentlyContinue)) {
    throw "Open a Developer PowerShell with Windows SDK rc.exe on PATH."
}
$env:CARGO_TARGET_DIR = Join-Path $PSScriptRoot 'target'
cargo test --locked --target $target
if ($LASTEXITCODE -ne 0) { throw "Rust test failed." }
cargo build --release --locked --target $target
if ($LASTEXITCODE -ne 0) { throw "Rust build failed." }
$build = Join-Path $PSScriptRoot 'dist\app'
if (Test-Path $build) {
    throw "Move the existing dist\app folder out of the way so no stale files get packaged."
}
New-Item -ItemType Directory -Force "$build\example" | Out-Null
Copy-Item "target\$target\release\LaxSearch.exe" -Destination $build
# MSVC links WebView2LoaderStatic.lib. GNU builds need the loader DLL beside the EXE.
Copy-Item -Recurse 'ui' -Destination $build
Copy-Item 'examples\reader\*' -Destination "$build\example"
Copy-Item 'LICENSE.txt','THIRD-PARTY.txt','README.txt' -Destination $build
$nsis = Get-Command makensis.exe -ErrorAction SilentlyContinue
if ($nsis) {
    $exe = $nsis.Source
} else {
    $exe = Join-Path ${env:ProgramFiles(x86)} 'NSIS\makensis.exe'
}
if (-not (Test-Path $exe)) { throw "NSIS not found. The unpacked application is in dist\app." }
& $exe /INPUTCHARSET UTF8 /V3 'installer\LaxSearch.nsi'
if ($LASTEXITCODE -ne 0) { throw "NSIS failed." }
Write-Host 'Done. See dist\LaxSearch-Setup-0.2.0-x64.exe and dist\app.'
