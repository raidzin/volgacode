cargo +nightly test --features test
cargo build --release -p volgacode_cli -p volgacodelib -p volgacodelib_ora
cargo doc --package volgacodelib --package volgacodelib_ora --package volgacode --lib --no-deps

# Константы — пути и имена
$BasePath = ".\target\result"
$ZipPath  = ".\target\volacode.zip"

$Folder1Name = "volgacodelib_ora"
$Folder2Name = "volgacodelib"
$Folder3Name = "volgacode"

# FolderA: 2 файла
$SourceFileA1  = ".\target\release\volgacodelib_ora-no_alloc.dll"
$SourceFileA2  = ".\target\release\volgacodelib_ora-with_alloc.dll"
$SourceFileA3  = ".\crates\volgacodelib_ora\examples\create_lib.sql"

# FolderB: 3 файла
$SourceFileB1  = ".\target\release\volgacodelib.dll"
$SourceFileB2  = ".\crates\volgacodelib\volgacodelib.h"
$SourceFileB3  = ".\crates\volgacodelib\examples"

# FolderC: 1 файл
$SourceFileC1  = ".\target\release\volgacode_cli.exe"

# Удаляем старую папку, если есть
if (Test-Path -Path $BasePath) {
    Remove-Item -Path $BasePath -Force -Recurse
}

New-Item -ItemType Directory -Path $BasePath | Out-Null

# Создаём 3 папки внутри базовой
$Folder1Path = Join-Path -Path $BasePath -ChildPath $Folder1Name
$Folder2Path = Join-Path -Path $BasePath -ChildPath $Folder2Name
$Folder3Path = Join-Path -Path $BasePath -ChildPath $Folder3Name

New-Item -ItemType Directory -Path $Folder1Path | Out-Null
New-Item -ItemType Directory -Path $Folder2Path | Out-Null
New-Item -ItemType Directory -Path $Folder3Path | Out-Null

# Функция для копирования файла с проверкой существования
function Copy-SourceFile {
    param (
        $SourcePath,
        $DestPath
    )

    if (Test-Path -Path $SourcePath) {
        Copy-Item -Path $SourcePath -Destination $DestPath -Force
        Write-Host "COPIED: $SourcePath -> $DestPath"
    }
    if (-not (Test-Path -Path $SourcePath)) {
        Write-Host "NOT FOUND: $SourcePath -> $DestPath"
    }
}



Copy-SourceFile -SourcePath $SourceFileB1 -DestPath (Join-Path -Path $Folder2Path -ChildPath (Split-Path $SourceFileB1 -Leaf))
Copy-SourceFile -SourcePath $SourceFileB2 -DestPath (Join-Path -Path $Folder2Path -ChildPath (Split-Path $SourceFileB2 -Leaf))
Copy-Item -Recurse -Path $SourceFileB3 -Destination (Join-Path -Path $Folder2Path -ChildPath (Split-Path $SourceFileB3 -Leaf))

Copy-SourceFile -SourcePath $SourceFileC1 -DestPath (Join-Path -Path $Folder3Path -ChildPath (Split-Path $SourceFileC1 -Leaf))

# Копируем файлы в соответствующие папки
Copy-Item ".\target\release\volgacodelib_ora.dll" ".\target\release\volgacodelib_ora-no_alloc.dll"
Copy-SourceFile -SourcePath $SourceFileA1 -DestPath (Join-Path -Path $Folder1Path -ChildPath (Split-Path $SourceFileA1 -Leaf))
cargo build --release --package volgacodelib_ora --features ora-alloc
Copy-Item ".\target\release\volgacodelib_ora.dll" ".\target\release\volgacodelib_ora-with_alloc.dll"
Copy-SourceFile -SourcePath $SourceFileA2 -DestPath (Join-Path -Path $Folder1Path -ChildPath (Split-Path $SourceFileA2 -Leaf))
Copy-SourceFile -SourcePath $SourceFileA3 -DestPath (Join-Path -Path $Folder1Path -ChildPath (Split-Path $SourceFileA3 -Leaf))

Copy-Item -Recurse -Path ".\target\doc" -Destination $BasePath
Copy-Item -Recurse -Path ".\infra\open-documentation.bat" -Destination $BasePath

Remove-Item -Path ".\target\result\doc\src" -Force -Recurse

# Удаляем старый ZIP, если есть
if (Test-Path -Path $ZipPath) {
    Remove-Item -Path $ZipPath -Force
}

# Создаём ZIP-архив из содержимого базовой папки
Compress-Archive -Path "$BasePath\*" -DestinationPath $ZipPath -Force

Write-Host "Created: $ZipPath"

explorer $BasePath
