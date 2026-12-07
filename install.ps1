# Installs Ekran from GitHub Releases on Windows (x86_64).
#
#   irm https://raw.githubusercontent.com/muskec06/ekran/main/install.ps1 | iex
#
# EKRAN_VERSION      tag to install, e.g. v0.1.0 (default: the latest release;
#                    pre-releases only when named)
# EKRAN_INSTALL_DIR  where to put ekran.exe (default: %LOCALAPPDATA%\Programs\ekran)
# EKRAN_BASE_URL     download base, for mirrors and tests
#
# Downloads one archive and SHA256SUMS, checks the checksum, copies ekran.exe
# and adds its folder to the user PATH. Touches nothing else.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$repoUrl = if ($env:EKRAN_BASE_URL) { $env:EKRAN_BASE_URL } else { 'https://github.com/muskec06/ekran/releases' }
$dir = if ($env:EKRAN_INSTALL_DIR) { $env:EKRAN_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA 'Programs\ekran' }
$version = $env:EKRAN_VERSION
$base = if ($version) { "$repoUrl/download/$version" } else { "$repoUrl/latest/download" }

$arch = $env:PROCESSOR_ARCHITECTURE
if ($arch -ne 'AMD64' -and $arch -ne 'ARM64') { throw "ekran install: unsupported CPU $arch" }
# ARM64 Windows runs the x86_64 build through emulation.
$target = 'x86_64-pc-windows-msvc'
$archive = "ekran-$target.zip"

$tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("ekran-" + [guid]::NewGuid())
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
    Write-Host "ekran install: downloading $archive ($(if ($version) { $version } else { 'latest' }))"
    Invoke-WebRequest -UseBasicParsing -Uri "$base/$archive" -OutFile (Join-Path $tmp $archive)
    Invoke-WebRequest -UseBasicParsing -Uri "$base/SHA256SUMS" -OutFile (Join-Path $tmp 'SHA256SUMS')

    $expected = Get-Content (Join-Path $tmp 'SHA256SUMS') |
        ForEach-Object { $p = $_ -split '\s+'; if ($p[1] -eq $archive -or $p[1] -eq "*$archive") { $p[0] } } |
        Select-Object -First 1
    if (-not $expected) { throw "ekran install: $archive is not listed in SHA256SUMS" }
    $actual = (Get-FileHash -Algorithm SHA256 (Join-Path $tmp $archive)).Hash.ToLower()
    if ($actual -ne $expected.ToLower()) { throw "ekran install: checksum mismatch for $archive (expected $expected, got $actual)" }

    Expand-Archive -Path (Join-Path $tmp $archive) -DestinationPath $tmp
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    Copy-Item (Join-Path $tmp "ekran-$target\ekran.exe") (Join-Path $dir 'ekran.exe') -Force
} finally {
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}

$exe = Join-Path $dir 'ekran.exe'
Write-Host "ekran install: installed $(& $exe --version) to $exe"
$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
if (-not (($userPath -split ';') -contains $dir)) {
    [Environment]::SetEnvironmentVariable('Path', ($(if ($userPath) { "$userPath;" } else { '' }) + $dir), 'User')
    Write-Host "ekran install: added $dir to your PATH (open a new terminal to use it)"
}
