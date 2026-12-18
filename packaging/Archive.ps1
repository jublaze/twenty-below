param([switch]$LocalArt)
$ErrorActionPreference='Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)
$flavor = if ($LocalArt) {'Personal'} else {'Public'}
$folder = (Resolve-Path -LiteralPath "dist/Twenty-Below-3.0-$flavor").Path
$archive = "$folder-win64.zip"
Add-Type -AssemblyName System.IO.Compression.FileSystem
$files = @('Twenty Below.exe','Read me.txt','game/below.exe','game/godot.exe','game/client/main.gd','game/client/world.gd','game/client/music.gd','game/client/stonework.gd','game/client/cast.gd','game/client/engraving.gd','game/client/project.godot','game/client/people.png','game/client/townsfolk.png','game/client/main.tscn','licenses/Godot.txt')
foreach ($cue in ('bellworks','blade','chain','choir','cistern','coins','duel','ember','feet','fold','forge','hearth','impact','parry','vow','ward','water')) { $files += "game/client/sound/$cue.ogg" }
if ($LocalArt) {
    $files += 'Personal edition.txt'
    $files += 'game/.private/calendar.txt'
    $names = @('fighter','wizard','alyssa','orinda','regis','alley_rogue','hero_barbarian','hero_bell_knight','hero_ranger','hero_psion','hero_bard','pip','kobold_king','npc_bram','npc_vex','npc_martha','urban_cutpurse','urban_footpad','urban_watchman','urban_cultist','weapon_sword','weapon_staff','weapon_mace','weapon_dagger','weapon_shield','weapon_axe','weapon_bow','weapon_lute','weapon_orb','prop_wellhead','prop_hearth','prop_bell_plinth','prop_lift_cage','prop_blue_anvil','prop_organ_pipes','prop_chest','prop_vault_door','prop_watch_post','prop_mirror','prop_riddle_altar','prop_pedestal','prop_notice_board','prop_iron_grille') + (0..5 | ForEach-Object { "local$_" }) + (0..18 | Where-Object { $_ -ne 7 } | ForEach-Object { "beast$_" }) + (0..13 | ForEach-Object { "saint$_" })
    foreach ($name in $names) { $files += "game/.private/$name.glb" }
}
foreach ($license in Get-ChildItem -LiteralPath "$folder/licenses" -Recurse -File -Filter 'LICENSE*') {
    $files += $license.FullName.Substring($folder.Length+1).Replace('\','/')
}
$stream = [IO.File]::Open($archive,[IO.FileMode]::Create)
$zip = [IO.Compression.ZipArchive]::new($stream,[IO.Compression.ZipArchiveMode]::Create)
try {
    foreach ($file in $files) {
        [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip,(Join-Path $folder $file),"Twenty-Below-3.0-$flavor/$file",[IO.Compression.CompressionLevel]::Fastest) | Out-Null
    }
} finally {
    $zip.Dispose()
    $stream.Dispose()
}
$hash=(Get-FileHash -Algorithm SHA256 -LiteralPath $archive).Hash
"$hash  Twenty-Below-3.0-$flavor-win64.zip" | Set-Content -Encoding ascii -LiteralPath "$archive.sha256"
Write-Output "$archive   $hash"
