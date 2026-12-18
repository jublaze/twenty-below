param([switch]$LocalArt, [string]$Godot = $env:GODOT)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)
if (!$Godot) { $Godot = if (Test-Path .tools/godot.exe) { '.tools/godot.exe' } else { (Get-Command godot).Source } }
$Godot = (Resolve-Path -LiteralPath $Godot).Path
$flavor = if ($LocalArt) {'Personal'} else {'Public'}
$folder = Join-Path (Get-Location) "dist/Twenty-Below-3.0-$flavor"
if (Test-Path -LiteralPath $folder) { Remove-Item -LiteralPath $folder -Recurse -Force }
$stage = Join-Path $folder 'game'
$client = Join-Path $stage 'client'
$notices = Join-Path $folder 'licenses'
foreach ($dir in $client,$notices) { New-Item -ItemType Directory -Path $dir -Force | Out-Null }
cargo build --release --offline --locked --manifest-path engine/Cargo.toml
if ($LASTEXITCODE) { throw 'Rust release build failed' }
rustc --edition 2021 -C opt-level=s packaging/windows.rs -o "$folder/Twenty Below.exe"
if ($LASTEXITCODE) { throw 'Windows launcher build failed' }
Copy-Item -LiteralPath 'engine/target/release/below.exe' -Destination $stage
Copy-Item -LiteralPath $Godot -Destination "$stage/godot.exe"
Copy-Item -LiteralPath 'packaging/Read me.txt' -Destination $folder
foreach ($file in 'main.gd','main.tscn','world.gd','music.gd','stonework.gd','cast.gd','engraving.gd','project.godot','people.png','townsfolk.png') {
    Copy-Item -LiteralPath "client/$file" -Destination $client
}
New-Item -ItemType Directory -Path "$client/sound" -Force | Out-Null
foreach ($cue in ('bellworks','blade','chain','choir','cistern','coins','duel','ember','feet','fold','forge','hearth','impact','parry','vow','ward','water')) { Copy-Item -LiteralPath "client/sound/$cue.ogg" -Destination "$client/sound" }
if ($LocalArt) {
    $art = Join-Path $stage '.private'
    New-Item -ItemType Directory -Path $art -Force | Out-Null
    $names = @('fighter','wizard','alyssa','orinda','regis','alley_rogue','hero_barbarian','hero_bell_knight','hero_ranger','hero_psion','hero_bard','pip','kobold_king','npc_bram','npc_vex','npc_martha','urban_cutpurse','urban_footpad','urban_watchman','urban_cultist','weapon_sword','weapon_staff','weapon_mace','weapon_dagger','weapon_shield','weapon_axe','weapon_bow','weapon_lute','weapon_orb','prop_wellhead','prop_hearth','prop_bell_plinth','prop_lift_cage','prop_blue_anvil','prop_organ_pipes','prop_chest','prop_vault_door','prop_watch_post','prop_mirror','prop_riddle_altar','prop_pedestal','prop_notice_board','prop_iron_grille') + (0..5 | ForEach-Object { "local$_" }) + (0..18 | Where-Object { $_ -ne 7 } | ForEach-Object { "beast$_" }) + (0..13 | ForEach-Object { "saint$_" })
    foreach ($name in $names) { Copy-Item -LiteralPath ".private/$name.glb" -Destination $art }
    Copy-Item -LiteralPath '.private/calendar.txt' -Destination $art
    'Private art edition for local play. Keep this folder and archive private.' | Set-Content -LiteralPath "$folder/Personal edition.txt"
}
$metadata = cargo metadata --manifest-path engine/Cargo.toml --format-version 1 --offline --locked | ConvertFrom-Json
if ($LASTEXITCODE) { throw 'Dependency inventory failed' }
foreach ($package in $metadata.packages) {
    if (!$package.source) { continue }
    $crate = Split-Path -Parent $package.manifest_path
    $destination = Join-Path $notices "$($package.name)-$($package.version)"
    New-Item -ItemType Directory -Path $destination -Force | Out-Null
    Get-ChildItem -LiteralPath $crate -File -Recurse -Filter 'LICENSE*' | Copy-Item -Destination $destination
}
& $Godot --headless --path client --script ../packaging/notices.gd -- "$notices/Godot.txt" | Out-Host
if (!(Test-Path -LiteralPath "$notices/Godot.txt")) { throw 'Godot notices missing' }
Write-Output "Ready at $folder"
