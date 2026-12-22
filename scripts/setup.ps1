[CmdletBinding()]
param([switch]$SkipBuildTools)
$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
function Test-Command([string]$Name) { return [bool](Get-Command $Name -ErrorAction SilentlyContinue) }
if (-not [Environment]::Is64BitOperatingSystem) { throw "64-bit Windows is required." }
$ProjectRoot = Split-Path -Parent $PSScriptRoot
Set-Location $ProjectRoot
Write-Host "SaifCord V2 - Rust + egui setup" -ForegroundColor Green

if (-not (Test-Command "rustup")) {
    $RustupInstaller = Join-Path $env:TEMP "saifcord-rustup-init.exe"
    Invoke-WebRequest -Uri "https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe" -OutFile $RustupInstaller
    Start-Process -FilePath $RustupInstaller -ArgumentList @("-y", "--default-toolchain", "stable", "--profile", "minimal", "--default-host", "x86_64-pc-windows-msvc") -Wait
    Remove-Item $RustupInstaller -Force -ErrorAction SilentlyContinue
}
$CargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
if (Test-Path $CargoBin) { $env:Path = "$CargoBin;$env:Path" }
if (-not (Test-Command "rustup") -or -not (Test-Command "cargo")) {
    throw "Rust was installed but cargo is unavailable. Reopen PowerShell and run setup.ps1 again."
}
rustup update stable
rustup default stable
rustup target add x86_64-pc-windows-msvc

if (-not $SkipBuildTools) {
    $VsRoot = [Environment]::GetFolderPath('ProgramFilesX86')
    $VsWhere = Join-Path $VsRoot "Microsoft Visual Studio\Installer\vswhere.exe"
    $HasCppTools = $false
    if (Test-Path $VsWhere) {
        $InstallPath = & $VsWhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
        if ($InstallPath) { $HasCppTools = $true }
    }
    if (-not $HasCppTools) {
        $Answer = Read-Host "The Windows native build requires Microsoft C++ Build Tools and a Windows SDK. Download/install them now? Large download (Y/N)"
        if ($Answer -match '^(Y|YES)$') {
            $VsInstaller = Join-Path $env:TEMP "saifcord-vs-buildtools.exe"
            Invoke-WebRequest -Uri "https://aka.ms/vs/17/release/vs_BuildTools.exe" -OutFile $VsInstaller
            $VsArgs = @("--wait", "--passive", "--norestart", "--add", "Microsoft.VisualStudio.Workload.VCTools", "--includeRecommended")
            $Process = Start-Process -FilePath $VsInstaller -ArgumentList $VsArgs -Verb RunAs -Wait -PassThru
            Remove-Item $VsInstaller -Force -ErrorAction SilentlyContinue
            if ($Process.ExitCode -notin @(0, 3010)) { throw "Build Tools installer failed with exit code $($Process.ExitCode)." }
        } else {
            Write-Warning "Skipped Build Tools. Cargo can download crates, but compiling SaifCord will not work until these tools are installed."
        }
    }
}
Write-Host "Downloading egui and Rust dependencies..." -ForegroundColor Cyan
cargo fetch
Write-Host "Setup finished. Open Developer PowerShell for Visual Studio, then run cargo check and cargo run." -ForegroundColor Green
