param([switch]$LocalArt)
$ErrorActionPreference='Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)
$flavor = if ($LocalArt) {'Personal'} else {'Public'}
$folder = (Resolve-Path -LiteralPath "dist/Twenty-Below-1.1-$flavor").Path
$archive = "$folder-win64.zip"
Add-Type -AssemblyName System.IO.Compression.FileSystem
$files = @('Twenty Below.exe','Read me.txt','game/below.exe','game/godot.exe','game/client/main.gd','game/client/world.gd','game/client/cast.gd','game/client/engraving.gd','game/client/project.godot','game/client/people.png','game/client/townsfolk.png','game/client/main.tscn','licenses/Godot.txt')
if ($LocalArt) {
    $files += 'Personal edition.txt'
    $files += 'game/.private/calendar.txt'
    $names = @('fighter','wizard','alyssa','orinda','regis') + (0..13 | ForEach-Object { "saint$_" })
    foreach ($name in $names) { $files += "game/.private/$name.glb" }
}
foreach ($license in Get-ChildItem -LiteralPath "$folder/licenses" -Recurse -File -Filter 'LICENSE*') {
    $files += $license.FullName.Substring($folder.Length+1).Replace('\','/')
}
$stream = [IO.File]::Open($archive,[IO.FileMode]::Create)
$zip = [IO.Compression.ZipArchive]::new($stream,[IO.Compression.ZipArchiveMode]::Create)
try {
    foreach ($file in $files) {
        [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip,(Join-Path $folder $file),"Twenty-Below-1.1-$flavor/$file",[IO.Compression.CompressionLevel]::Fastest) | Out-Null
    }
} finally {
    $zip.Dispose()
    $stream.Dispose()
}
$hash=(Get-FileHash -Algorithm SHA256 -LiteralPath $archive).Hash
"$hash  Twenty-Below-1.1-$flavor-win64.zip" | Set-Content -Encoding ascii -LiteralPath "$archive.sha256"
Write-Output "$archive   $hash"
