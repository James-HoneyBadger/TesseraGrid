# Build a portable Windows ZIP from a release binary.
#
# Usage (from the repository root, after a Windows release build):
#   powershell -File packaging/windows/build-zip.ps1
#
# Unvalidated: requires the Windows binary to already be built; the ZIP is
# assembled structurally only.

param(
  [string]$Binary = "tessera-grid-rs\target\release\tessera.exe",
  [string]$Version = "6.6.0"
)

$ErrorActionPreference = "Stop"
$dist = "dist\tessera-windows-x86_64-$Version"
if (Test-Path $dist) { Remove-Item -Recurse -Force $dist }
New-Item -ItemType Directory -Force -Path $dist | Out-Null

Copy-Item $Binary "$dist\tessera.exe"
Copy-Item "README.md" $dist
Copy-Item "LICENSE" $dist
Copy-Item "docs\user-guide.md" $dist

# Record architecture for the qualification report instead of trusting names.
if (Get-Command dumpbin -ErrorAction SilentlyContinue) {
  dumpbin /headers "$Binary" | Select-String "machine"
}

Compress-Archive -Path "$dist\*" -DestinationPath "dist\tessera-windows-x86_64-$Version.zip" -Force
