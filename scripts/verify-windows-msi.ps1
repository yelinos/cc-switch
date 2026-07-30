param(
  [Parameter(Mandatory = $true)]
  [string]$Path
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$expectedProductName = 'Pi Switch'
$expectedManufacturer = 'Pi Switch Contributors'
$expectedUpgradeCode = '001b8e88-04ee-58e3-83f0-470563e2dffc'
$resolvedPath = (Resolve-Path -LiteralPath $Path).Path

$installer = New-Object -ComObject WindowsInstaller.Installer
$database = $installer.OpenDatabase($resolvedPath, 0)

function Get-MsiProperty {
  param(
    [Parameter(Mandatory = $true)]
    $Database,
    [Parameter(Mandatory = $true)]
    [string]$Name
  )

  $escapedName = $Name.Replace("'", "''")
  $view = $Database.OpenView(
    "SELECT ``Value`` FROM ``Property`` WHERE ``Property`` = '$escapedName'"
  )
  $view.Execute()
  $record = $view.Fetch()
  if ($null -eq $record) {
    throw "MSI property '$Name' was not found"
  }
  return $record.StringData(1)
}

$productName = Get-MsiProperty -Database $database -Name 'ProductName'
$manufacturer = Get-MsiProperty -Database $database -Name 'Manufacturer'
$upgradeCode = Get-MsiProperty -Database $database -Name 'UpgradeCode'
$normalizedUpgradeCode = $upgradeCode.Trim('{}').ToLowerInvariant()

if ($productName -ne $expectedProductName) {
  throw "Refusing mislabeled MSI: ProductName is '$productName'"
}
if ($manufacturer -ne $expectedManufacturer) {
  throw "Refusing mislabeled MSI: Manufacturer is '$manufacturer'"
}
if ($normalizedUpgradeCode -ne $expectedUpgradeCode) {
  throw "Refusing MSI with unexpected UpgradeCode: '$upgradeCode'"
}

Write-Host "Verified MSI identity: $productName / $manufacturer / $upgradeCode"
