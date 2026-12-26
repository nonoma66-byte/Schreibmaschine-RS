$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $MyInvocation.MyCommand.Path
$TauriDir = Join-Path $Root "app\src-tauri"
$TauriCli = Join-Path $Root "app\ui\node_modules\.bin\tauri.cmd"

if (-not (Test-Path $TauriCli)) {
    throw "Lokale Tauri-CLI nicht gefunden: $TauriCli (bitte 'npm --prefix app/ui install' ausfuehren)"
}

Push-Location $TauriDir
try {
    & $TauriCli dev @args
    if ($LASTEXITCODE -ne 0) {
        throw "Tauri-Dev-Start fehlgeschlagen (Exit-Code $LASTEXITCODE)."
    }
}
finally {
    Pop-Location
}
