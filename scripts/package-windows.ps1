[CmdletBinding()]
param(
    [switch]$SkipDocs,
    [switch]$SkipBuild,
    [string]$OutputDir
)

$ErrorActionPreference = 'Stop'
$Root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path

function Invoke-Checked {
    param([string]$Label, [string]$FilePath, [string[]]$Arguments)
    # 编译器的 warning 走 stderr；Stop 策略会把原生命令的 stderr 误当成终止错误
    $previous = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        & $FilePath @Arguments
        $code = $LASTEXITCODE
    } finally {
        $ErrorActionPreference = $previous
    }
    if ($code -ne 0) {
        throw "$Label failed with exit code $code"
    }
}

Push-Location $Root
try {
    $cargoToml = Get-Content (Join-Path $Root 'Cargo.toml') -Raw
    if ($cargoToml -notmatch '(?ms)^\[workspace\.package\].*?^version\s*=\s*"([^"]+)"') {
        throw 'Cannot read workspace.package.version from Cargo.toml'
    }
    $Version = $Matches[1]
    $Version4 = if ($Version -match '^\d+\.\d+\.\d+') { "$($Matches[0]).0" } else { '0.1.0.0' }

    if (-not $SkipDocs) {
        Push-Location (Join-Path $Root 'apps/docs')
        try {
            # 用 pnpm.cmd 直走原生进程：PowerShell 包装脚本的 stderr 提示在 Stop 策略下会被当成终止错误
            Invoke-Checked 'pnpm build (apps/docs)' 'pnpm.cmd' @('build')
        } finally {
            Pop-Location
        }
    }

    if (-not $SkipBuild) {
        Invoke-Checked 'cargo build --release' 'cargo' @('build', '-p', 'byte-pass-gpui', '--release')
    }

    $Exe = Join-Path $Root 'target\release\byte-pass-gpui.exe'
    $Docs = Join-Path $Root 'target\release\docs'
    $Icon = Join-Path $Root 'apps\desktop-gpui\assets\icon.ico'
    foreach ($Required in @($Exe, (Join-Path $Docs 'index.html'), $Icon)) {
        if (-not (Test-Path -LiteralPath $Required)) {
            throw "Missing packaging input: $Required"
        }
    }

    $MakensisCandidates = @($env:MAKENSIS, "$env:LOCALAPPDATA\tauri\NSIS\makensis.exe",
        "${env:ProgramFiles(x86)}\NSIS\makensis.exe", "$env:ProgramFiles\NSIS\makensis.exe")
    $Makensis = $null
    foreach ($Candidate in $MakensisCandidates) {
        if ($Candidate -and (Test-Path -LiteralPath $Candidate)) {
            $Makensis = $Candidate
            break
        }
    }
    if (-not $Makensis) {
        $FromPath = Get-Command makensis -ErrorAction SilentlyContinue
        if ($FromPath) { $Makensis = $FromPath.Source }
    }
    if (-not $Makensis) {
        throw 'makensis.exe not found. Install NSIS (or the Tauri NSIS cache) or set $env:MAKENSIS.'
    }

    if (-not $OutputDir) { $OutputDir = Join-Path $Root 'dist' }
    New-Item -ItemType Directory -Force -Path $OutputDir | Out-Null
    $OutFile = Join-Path (Resolve-Path $OutputDir).Path "byte-pass_${Version}_x64-setup.exe"
    if (Test-Path -LiteralPath $OutFile) { Remove-Item -LiteralPath $OutFile -Force }

    $DocBytes = (Get-ChildItem -LiteralPath $Docs -Recurse -File | Measure-Object -Property Length -Sum).Sum
    $EstimatedKb = [int][math]::Ceiling((((Get-Item -LiteralPath $Exe).Length + $DocBytes)) / 1KB)

    $Nsi = Join-Path $Root 'packaging\installer.nsi'
    $Defines = @(
        "/DAPP_VERSION=$Version",
        "/DAPP_VERSION4=$Version4",
        "/DAPP_EXE=$Exe",
        "/DDOCS_DIR=$Docs",
        "/DICON=$Icon",
        "/DOUT_FILE=$OutFile",
        "/DESTIMATED_KB=$EstimatedKb"
    )
    Write-Host "Packaging byte-pass $Version -> $OutFile"
    Invoke-Checked 'makensis' $Makensis ($Defines + @($Nsi))

    $Item = Get-Item -LiteralPath $OutFile
    $Hash = Get-FileHash -LiteralPath $OutFile -Algorithm SHA256
    Write-Host ("Installer: {0} ({1:N0} bytes / {2:N2} MiB)" -f $Item.FullName, $Item.Length, ($Item.Length / 1MB))
    Write-Host ("SHA256:    {0}" -f $Hash.Hash)
} finally {
    Pop-Location
}
