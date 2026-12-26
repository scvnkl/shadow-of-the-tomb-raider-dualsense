#Requires -Version 7.2
param([string]$Compiler = 'rustc.exe')
$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath $PSScriptRoot
$oldPath = $env:PATH
try {
$target = 'i686-pc-windows-gnu'
$sysroot = & $Compiler --print sysroot
if ($LASTEXITCODE) {throw 'rustc not found'}
$tools = Join-Path $sysroot "lib\rustlib\$target\bin\self-contained"
$env:PATH="$tools;$env:PATH"
$opts=@('--edition=2021','--target',$target,'-C','link-self-contained=yes','-C','linker=i686-w64-mingw32-gcc.exe','-C','opt-level=2','-C','strip=symbols','-C','link-arg=-Wl,--no-insert-timestamp',"--remap-path-prefix=$HOME=/home","--remap-path-prefix=$sysroot=/rust")
New-Item -ItemType Directory -Force -Path .\dist,.\build | Out-Null
& .\Get-Client.ps1
Copy-Item -LiteralPath .\dist\ViGEmClient.dll -Destination .\build\ViGEmClient.dll
& $Compiler @opts --test .\src\main.rs -o .\build\tests.exe
if ($LASTEXITCODE) {throw 'Test compilation failed'}
& .\build\tests.exe
if ($LASTEXITCODE) {throw 'Tests failed'}
& $Compiler @opts .\src\main.rs -o .\dist\TombPad.exe
if ($LASTEXITCODE) {throw 'Compilation failed'}
} finally { $env:PATH = $oldPath; Pop-Location }
