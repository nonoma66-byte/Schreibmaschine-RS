param(
    [switch]$Clean
)

$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $MyInvocation.MyCommand.Path
$TauriConfPath = Join-Path $Root "app\src-tauri\tauri.conf.json"
$DistDir = Join-Path $Root "dist_installer"
$TauriDir = Join-Path $Root "app\src-tauri"
$TauriCli = Join-Path $Root "app\ui\node_modules\.bin\tauri.cmd"

if (-not (Test-Path $TauriConfPath)) {
    throw "tauri.conf.json nicht gefunden: $TauriConfPath"
}
if (-not (Test-Path $TauriCli)) {
    throw "Lokale Tauri-CLI nicht gefunden: $TauriCli (bitte 'npm --prefix app/ui install' ausfuehren)"
}

$Conf = Get-Content -Path $TauriConfPath -Raw -Encoding UTF8 | ConvertFrom-Json
$Version = $Conf.version
Write-Host "=== Schreibmaschine RS Release-Build v$Version ===" -ForegroundColor Cyan

if ($Clean -and (Test-Path $DistDir)) {
    Write-Host "Bereinige dist_installer..." -ForegroundColor Yellow
    Remove-Item -Path $DistDir -Recurse -Force
}
New-Item -ItemType Directory -Force -Path $DistDir | Out-Null

# 1. Tauri Release-Build (inkl. NSIS-Installer)
Push-Location $TauriDir
try {
    & $TauriCli build --bundles nsis
    if ($LASTEXITCODE -ne 0) {
        throw "Tauri-Release-Build fehlgeschlagen (Exit-Code $LASTEXITCODE)."
    }
}
finally {
    Pop-Location
}

# 2. NSIS-Installer nach dist_installer kopieren
$ReleaseDir = Join-Path $Root "target\release"
$NsisDir = Join-Path $ReleaseDir "bundle\nsis"
$ExeSrc = Join-Path $ReleaseDir "schreibmaschine-rs.exe"

if (-not (Test-Path $ExeSrc)) {
    throw "Release-Executable nicht gefunden: $ExeSrc"
}

$SetupSrc = Get-ChildItem -Path $NsisDir -Filter "*setup.exe" -ErrorAction SilentlyContinue |
    Sort-Object LastWriteTime -Descending |
    Select-Object -First 1
if (-not $SetupSrc) {
    throw "NSIS-Installer (*setup.exe) nicht gefunden in: $NsisDir"
}

$SetupDst = Join-Path $DistDir "Schreibmaschine-RS_v${Version}_Setup.exe"
Copy-Item -Path $SetupSrc.FullName -Destination $SetupDst -Force

# 3. Portable-ZIP erstellen (inkl. portable.flag -> ./data/)
$PortableZip = Join-Path $DistDir "Schreibmaschine-RS_v${Version}_Portable.zip"
$StageRoot = Join-Path $env:TEMP ("sm_rs_portable_" + [guid]::NewGuid().ToString("N"))
$StageDir = Join-Path $StageRoot "Schreibmaschine-RS"
New-Item -ItemType Directory -Force -Path $StageDir | Out-Null

try {
    Copy-Item -Path $ExeSrc -Destination (Join-Path $StageDir "schreibmaschine-rs.exe") -Force

    $AssetsDst = Join-Path $StageDir "assets"
    New-Item -ItemType Directory -Force -Path $AssetsDst | Out-Null
    foreach ($sub in @("templates", "presets", "themes", "plugins", "sounds", "splash", "dicts", "csl")) {
        $srcSub = Join-Path $Root "assets\$sub"
        if (Test-Path $srcSub) {
            Copy-Item -Path $srcSub -Destination (Join-Path $AssetsDst $sub) -Recurse -Force
        }
    }
    $resourcesToml = Join-Path $Root "assets\resources.toml"
    if (Test-Path $resourcesToml) {
        Copy-Item -Path $resourcesToml -Destination (Join-Path $AssetsDst "resources.toml") -Force
    }

    foreach ($docFile in @("LICENSE", "LICENSES.txt", "README.md")) {
        $srcDoc = Join-Path $Root $docFile
        if (Test-Path $srcDoc) {
            Copy-Item -Path $srcDoc -Destination (Join-Path $StageDir $docFile) -Force
        }
    }

    # Marker fuer Portable-Modus (./data/ statt AppData)
    Set-Content -Path (Join-Path $StageDir "portable.flag") -Value "" -Encoding UTF8

    if (Test-Path $PortableZip) {
        Remove-Item -Path $PortableZip -Force
    }
    Compress-Archive -Path "$StageDir\*" -DestinationPath $PortableZip -CompressionLevel Optimal
}
finally {
    if (Test-Path $StageRoot) {
        Remove-Item -Path $StageRoot -Recurse -Force
    }
}

# 4. Artefakte & Portable-ZIP verifizieren
foreach ($artifact in @($SetupDst, $PortableZip)) {
    if (-not (Test-Path $artifact)) {
        throw "Artefakt fehlt: $artifact"
    }
    $sizeMB = [math]::Round((Get-Item $artifact).Length / 1MB, 2)
    Write-Host "OK: $(Split-Path -Leaf $artifact) ($sizeMB MB)" -ForegroundColor Green
    if ($sizeMB -lt 10) {
        throw "Artefakt unerwartet klein ($sizeMB MB): $artifact"
    }
}

Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip = [System.IO.Compression.ZipFile]::OpenRead($PortableZip)
try {
    $names = $zip.Entries | ForEach-Object { $_.FullName -replace '\\', '/' }
    foreach ($req in @("portable.flag", "schreibmaschine-rs.exe", "assets/templates/universal.typ")) {
        if (-not ($names -contains $req)) {
            throw "Pflichtdatei fehlt in Portable-ZIP: $req"
        }
    }
    $forbidden = $names | Where-Object { $_ -match '\.(dic|aff)$' -or $_ -match '(^|/)openthesaurus\.txt$' }
    if ($forbidden) {
        throw ("Lizenz-Check fehlgeschlagen! Unerlaubte Dateien in Portable-ZIP: " + ($forbidden -join ", "))
    }
    Write-Host "Portable-ZIP-Pruefung bestanden ($($names.Count) Eintraege, Lizenz-Check sauber)." -ForegroundColor Green
}
finally {
    $zip.Dispose()
}

Write-Host "=== Release-Build v$Version erfolgreich abgeschlossen ===" -ForegroundColor Cyan
