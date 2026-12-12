<#
  Builds 3ibada.msix from the Rust release exe.

  Store upload (Partner Center signs the package, no certificate needed):
    .\build-msix.ps1 -IdentityName "<Package/Identity/Name from Partner Center>" `
                     -Publisher "<Package/Identity/Publisher from Partner Center>" `
                     -PublisherDisplay "<Publisher display name>"

  Local test install (self-signed; trusting the certificate needs an admin prompt):
    .\build-msix.ps1 -Sign
#>
param(
  [string]$IdentityName = "Bosaj.3ibada",
  [string]$Publisher = "CN=Bosaj",
  [string]$PublisherDisplay = "Oussama Elhadji",
  [string]$Version = "",
  [switch]$Sign,
  [switch]$SkipBuild
)
$ErrorActionPreference = "Stop"
$root = Resolve-Path "$PSScriptRoot\..\.."
$native = Join-Path $root "native"
$out = Join-Path $root "dist"
$stage = Join-Path $out "msix-stage"

# Windows SDK tools
$sdk = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64" -Directory |
  Where-Object { Test-Path (Join-Path $_.FullName "makeappx.exe") } |
  Sort-Object { [version]$_.Parent.Name } -Descending | Select-Object -First 1
if (-not $sdk) { throw "Windows 10/11 SDK not found (needs makeappx.exe and signtool.exe)." }
$makeappx = Join-Path $sdk.FullName "makeappx.exe"
$signtool = Join-Path $sdk.FullName "signtool.exe"

if (-not $SkipBuild) {
  Push-Location $native; cargo build --release; if ($LASTEXITCODE) { throw "cargo build failed" }; Pop-Location
}
if (-not $Version) {
  $v = (Select-String -Path (Join-Path $native "Cargo.toml") -Pattern '^version = "(.+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
  $Version = "$v.0"   # MSIX needs four parts; the Store requires the last one to be 0
}

Remove-Item $stage -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force $stage | Out-Null
Copy-Item (Join-Path $native "target\release\3ibada.exe") $stage
& (Join-Path $PSScriptRoot "make-assets.ps1") -Out (Join-Path $stage "Assets") | Out-Null

$manifest = Get-Content (Join-Path $PSScriptRoot "AppxManifest.xml") -Raw
$manifest = $manifest.Replace("{{IDENTITY_NAME}}", $IdentityName).Replace("{{PUBLISHER}}", $Publisher).Replace("{{PUBLISHER_DISPLAY}}", $PublisherDisplay).Replace("{{VERSION}}", $Version)
[IO.File]::WriteAllText((Join-Path $stage "AppxManifest.xml"), $manifest, (New-Object Text.UTF8Encoding $false))

$msix = Join-Path $out "3ibada-$Version-x64.msix"
& $makeappx pack /o /d $stage /p $msix
if ($LASTEXITCODE) { throw "makeappx failed" }

if ($Sign) {
  $pfx = Join-Path $out "3ibada-test.pfx"
  $cert = Get-ChildItem Cert:\CurrentUser\My | Where-Object { $_.Subject -eq $Publisher -and $_.HasPrivateKey } | Select-Object -First 1
  if (-not $cert) {
    $cert = New-SelfSignedCertificate -Type Custom -Subject $Publisher -KeyUsage DigitalSignature -FriendlyName "3ibada test signing" `
      -CertStoreLocation Cert:\CurrentUser\My -TextExtension @("2.5.29.37={text}1.3.6.1.5.5.7.3.3", "2.5.29.19={text}")
  }
  $pwd = ConvertTo-SecureString -String "3ibada-test" -Force -AsPlainText
  Export-PfxCertificate -Cert $cert -FilePath $pfx -Password $pwd | Out-Null
  Export-Certificate -Cert $cert -FilePath (Join-Path $out "3ibada-test.cer") | Out-Null
  & $signtool sign /fd SHA256 /f $pfx /p "3ibada-test" $msix
  if ($LASTEXITCODE) { throw "signtool failed" }
  Write-Output "Signed. To install on this PC, trust dist\3ibada-test.cer once (admin):"
  Write-Output "  Import-Certificate -FilePath `"$out\3ibada-test.cer`" -CertStoreLocation Cert:\LocalMachine\TrustedPeople"
  Write-Output "then double-click $msix or run: Add-AppxPackage `"$msix`""
}
Write-Output "MSIX: $msix"
