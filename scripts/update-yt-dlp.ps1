<#
.SYNOPSIS
Puts the newest yt-dlp beside YTNative, in dist\YTNative\yt-dlp.

.DESCRIPTION
Downloads yt-dlp's unpacked Windows edition (about 24 MB) from its GitHub page
and checks it against the checksum published there. It starts about a second
sooner than the single-file yt-dlp that winget installs, for every video.

Run it again whenever videos stop playing: YouTube changes often, and this
edition does not update itself. It changes nothing outside that folder.

.PARAMETER Folder
The folder that holds ytnative.exe, if it is not dist\YTNative.

.EXAMPLE
powershell -ExecutionPolicy Bypass -File scripts\update-yt-dlp.ps1
#>
param([string]$Folder)
$ErrorActionPreference = 'Stop'
# The progress bar makes Windows PowerShell's downloads many times slower.
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$page = 'https://github.com/yt-dlp/yt-dlp/releases/latest/download'
$name = 'yt-dlp_win.zip'
if (-not $Folder) { $Folder = Join-Path (Split-Path -Parent $PSScriptRoot) 'dist\YTNative' }
if (-not (Test-Path (Join-Path $Folder 'ytnative.exe'))) {
    throw "There is no ytnative.exe in $Folder. Run scripts\setup-windows.ps1 first."
}
$Folder = (Resolve-Path $Folder).Path
$current = Join-Path $Folder 'yt-dlp'
$new = Join-Path $Folder 'yt-dlp.new'
$old = Join-Path $Folder 'yt-dlp.old'
$zip = Join-Path $Folder 'yt-dlp.zip'
# Which download the folder came from, to skip one it already has.
$stamp = 'ytnative-download.sha256'

# What an earlier run that was cut short may have left.
if ((Test-Path $old) -and -not (Test-Path $current)) { Rename-Item $old 'yt-dlp' }
foreach ($path in $new, $old, $zip) {
    if (Test-Path $path) { Remove-Item $path -Recurse -Force }
}
try {
    $sums = (New-Object Net.WebClient).DownloadString("$page/SHA2-256SUMS")
    if ($sums -notmatch "(?m)^([0-9a-f]{64})\s+$([regex]::Escape($name))\s*$") {
        throw "yt-dlp's page lists no checksum for $name."
    }
    $expected = $Matches[1]
    $have = Join-Path $current $stamp
    if ((Test-Path $have) -and (Get-Content $have -TotalCount 1) -eq $expected) {
        Write-Host 'yt-dlp is already the newest.'
        return
    }

    Write-Host "Downloading $name from github.com/yt-dlp/yt-dlp"
    Invoke-WebRequest "$page/$name" -OutFile $zip -UseBasicParsing
    if ((Get-FileHash $zip -Algorithm SHA256).Hash -ne $expected) {
        throw 'The download does not match its published checksum. Nothing was changed; try again.'
    }
    Expand-Archive $zip $new
    $version = & (Join-Path $new 'yt-dlp.exe') --version
    if ($LASTEXITCODE -ne 0 -or -not $version) {
        throw 'The new yt-dlp does not run on this PC. Nothing was changed.'
    }
    Set-Content (Join-Path $new $stamp) $expected -Encoding ascii

    if (Test-Path $current) {
        try { Rename-Item $current 'yt-dlp.old' } catch {
            throw 'yt-dlp is in use. Close YTNative and run this again.'
        }
    }
    try { Rename-Item $new 'yt-dlp' } catch {
        if (Test-Path $old) { Rename-Item $old 'yt-dlp' }
        throw
    }
    Write-Host "Ready: yt-dlp $version. Restart YTNative if it is open."
} finally {
    foreach ($path in $new, $old, $zip) {
        if (Test-Path $path) { Remove-Item $path -Recurse -Force -ErrorAction SilentlyContinue }
    }
}
