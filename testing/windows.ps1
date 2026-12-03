$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')
function Check-Exit { if ($LASTEXITCODE -ne 0) { throw "Command failed: $LASTEXITCODE" } }
cargo test --locked --no-default-features
Check-Exit
cargo test --locked
Check-Exit
cargo build --locked --bins
Check-Exit
New-Item -ItemType Directory -Force artifacts | Out-Null
& .\target\debug\localsites.exe --screenshot artifacts\windows.png
Check-Exit
if (!(Test-Path artifacts\windows.png)) { throw 'Screenshot was not produced' }
