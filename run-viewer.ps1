param(
    [string]$Rom = (Join-Path $PSScriptRoot '../../Super Mario 64 (USA).z64'),
    [switch]$Inspect,
    [string]$Screenshot
)

$ErrorActionPreference = 'Stop'
$romPath = (Resolve-Path -LiteralPath $Rom).Path
$cargoCommand = Get-Command cargo -ErrorAction SilentlyContinue
if ($cargoCommand) {
    $cargoPath = $cargoCommand.Source
} else {
    $cargoPath = Join-Path $env:USERPROFILE '.cargo/bin/cargo.exe'
    if (-not (Test-Path -LiteralPath $cargoPath)) {
        throw 'Rust/Cargo is missing. Install stable Rust with rustup, then retry.'
    }
}

Push-Location $PSScriptRoot
try {
    if ($Inspect) {
        & $cargoPath run --locked -p sm64x -- --rom $romPath info
    } else {
        $viewerArguments = @('run', '--locked', '-p', 'sm64-viewer', '--', '--rom', $romPath, '--showcase')
        if ($Screenshot) {
            $viewerArguments += @('--shot', $Screenshot)
        }
        & $cargoPath @viewerArguments
    }
    if ($LASTEXITCODE -ne 0) { throw "Cargo exited with code $LASTEXITCODE" }
} finally {
    Pop-Location
}
