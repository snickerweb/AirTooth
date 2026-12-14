# Baut das Release-ZIP: dist\AirTooth-<Version>-windows-x64.zip samt Prüfsumme.
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$cargo = (Get-Command cargo -ErrorAction SilentlyContinue).Source
if (-not $cargo) { $cargo = "$env:USERPROFILE\.cargo\bin\cargo.exe" }

# Keine lokalen Pfade (mit Benutzernamen) in die exe schreiben; RUSTFLAGS ersetzt .cargo\config.toml
$env:RUSTFLAGS = "-C target-feature=+crt-static --remap-path-prefix=$env:USERPROFILE=~ --remap-path-prefix=$root=."
Push-Location "$root\rust"
try {
    & $cargo build --release --locked
    if ($LASTEXITCODE) { throw 'Bau fehlgeschlagen' }
    $meta = & $cargo metadata --format-version 1 --locked --filter-platform x86_64-pc-windows-msvc | ConvertFrom-Json
} finally { Pop-Location }

$version = ($meta.packages | Where-Object name -eq 'airtooth').version
$dist = "$root\dist"
$out = "$dist\AirTooth-$version"
if (Test-Path $dist) { Remove-Item $dist -Recurse -Force }
New-Item -ItemType Directory -Force "$out\rust\icons" | Out-Null
Copy-Item "$root\rust\target\release\AirTooth.exe", "$root\install.ps1", "$root\README.md", "$root\LICENSE", "$root\THIRD-PARTY-NOTICES.md" $out
Copy-Item "$root\rust\icons\app.ico" "$out\rust\icons"

# Lizenztexte aller eingebauten Bibliotheken sammeln
$used = $meta.resolve.nodes.id
$text = [Text.StringBuilder]::new()
foreach ($p in $meta.packages | Where-Object { $_.id -in $used -and $_.name -ne 'airtooth' } | Sort-Object name, version) {
    $files = Get-ChildItem (Split-Path $p.manifest_path) -File | Where-Object Name -match '^(LICEN[CS]E|COPYING|NOTICE|UNLICENSE)'
    [void]$text.AppendLine("==== $($p.name) $($p.version) ($($p.license)) $($p.repository)")
    if (-not $files) { [void]$text.AppendLine('Keine Lizenzdatei im Paket, siehe Projektseite.') }
    foreach ($f in $files) { [void]$text.AppendLine("---- $($f.Name)").AppendLine((Get-Content $f.FullName -Raw)) }
}
Set-Content "$out\LICENSES-RUST.txt" $text.ToString() -Encoding utf8

$zip = "$dist\AirTooth-$version-windows-x64.zip"
Compress-Archive "$out\*" $zip
"$((Get-FileHash $zip).Hash.ToLower())  $(Split-Path $zip -Leaf)" | Set-Content "$zip.sha256" -Encoding ascii
$zip
