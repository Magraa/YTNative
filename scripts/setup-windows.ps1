<#
.SYNOPSIS
Builds YTNative on Windows and puts it, ready to run, in dist\YTNative.

.DESCRIPTION
Needs Rust, Visual Studio's C++ build tools, and a folder with libmpv-2.dll
0.42 or newer (built with Lua) beside the DLLs it uses. Without -MpvFolder it
looks in an earlier dist\YTNative, an installed YTNative and MSYS2.

It downloads nothing itself (cargo fetches the Rust packages it lacks) and
changes nothing outside this folder, except for the shortcut you ask for.

.PARAMETER MpvFolder
The folder that holds libmpv-2.dll.

.PARAMETER Shortcut
Also adds YTNative to the Start menu.

.EXAMPLE
powershell -ExecutionPolicy Bypass -File scripts\setup-windows.ps1 -Shortcut
#>
param(
    [string]$MpvFolder,
    [switch]$Shortcut
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$native = Join-Path $root 'native\windows-x64'
$dist = Join-Path $root 'dist\YTNative'

function Find-MpvFolder {
    $places = @(
        $dist,
        (Join-Path $env:LOCALAPPDATA 'Programs\YTNative'),
        'C:\msys64\ucrt64\bin'
    )
    foreach ($place in $places) {
        if (Test-Path (Join-Path $place 'libmpv-2.dll')) { return $place }
    }
    throw 'No libmpv-2.dll found. Pass the folder that holds it with -MpvFolder.'
}

function Find-VcTool([string]$name) {
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (-not (Test-Path $vswhere)) { throw 'Visual Studio''s C++ build tools are not installed.' }
    $found = & $vswhere -latest -products * -find "VC\Tools\MSVC\**\bin\Hostx64\x64\$name" |
        Select-Object -Last 1
    if (-not $found) { throw "Visual Studio's C++ build tools have no $name." }
    return $found
}

if (-not $MpvFolder) { $MpvFolder = Find-MpvFolder }
$mpv = Join-Path $MpvFolder 'libmpv-2.dll'
if (-not (Test-Path $mpv)) { throw "There is no libmpv-2.dll in $MpvFolder." }
Write-Host "Using $mpv"

# The linker needs an import library, made here from the names the DLL offers.
New-Item -ItemType Directory -Force $native | Out-Null
$names = & (Find-VcTool 'dumpbin.exe') /nologo /exports $mpv | ForEach-Object {
    if ($_ -match '^\s+\d+\s+[0-9A-F]+\s+[0-9A-F]{8}\s+(mpv_\w+)') { $Matches[1] }
}
if (-not $names) { throw 'That libmpv-2.dll offers no mpv functions.' }
$definition = Join-Path $native 'mpv.def'
[IO.File]::WriteAllLines($definition, [string[]](@('LIBRARY libmpv-2.dll', 'EXPORTS') + $names))
& (Find-VcTool 'lib.exe') /nologo "/def:$definition" "/out:$(Join-Path $native 'mpv.lib')" /machine:x64 | Out-Null
if ($LASTEXITCODE -ne 0) { throw 'Could not make the link library.' }

Push-Location $root
try {
    & cargo build --locked --release
    if ($LASTEXITCODE -ne 0) { throw 'The build failed.' }
} finally {
    Pop-Location
}

New-Item -ItemType Directory -Force $dist | Out-Null
Copy-Item (Join-Path $root 'target\release\ytnative.exe') $dist -Force
if ((Resolve-Path $MpvFolder).Path -ne (Resolve-Path $dist).Path) {
    Copy-Item (Join-Path $MpvFolder '*.dll') $dist -Force
}
foreach ($file in 'LICENSE', 'NOTICE.md', 'THIRD_PARTY_NOTICES.md') {
    Copy-Item (Join-Path $root $file) $dist -Force
}

if (-not (Get-Command 'deno' -ErrorAction SilentlyContinue)) {
    Write-Warning 'deno is not installed: videos will not play without it (see docs\install.md).'
}
if (-not (Test-Path (Join-Path $dist 'yt-dlp\yt-dlp.exe'))) {
    if (Get-Command 'yt-dlp' -ErrorAction SilentlyContinue) {
        Write-Host 'Videos open about a second sooner after running scripts\update-yt-dlp.ps1.'
    } else {
        Write-Warning 'There is no yt-dlp: run scripts\update-yt-dlp.ps1, or videos will not play.'
    }
}

$exe = Join-Path $dist 'ytnative.exe'
if ($Shortcut) {
    $link = Join-Path ([Environment]::GetFolderPath('Programs')) 'YTNative.lnk'
    $shell = New-Object -ComObject WScript.Shell
    $entry = $shell.CreateShortcut($link)
    $entry.TargetPath = $exe
    $entry.WorkingDirectory = $dist
    $entry.Save()
    Write-Host 'Added YTNative to the Start menu.'
}
Write-Host "Ready: $exe"
