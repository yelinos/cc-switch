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
$invokeMethod = [System.Reflection.BindingFlags]::InvokeMethod
$getProperty = [System.Reflection.BindingFlags]::GetProperty

$installer = New-Object -ComObject WindowsInstaller.Installer
$database = $installer.GetType().InvokeMember(
  'OpenDatabase',
  $invokeMethod,
  $null,
  $installer,
  @($resolvedPath, 0)
)
if ($null -eq $database) {
  throw "Failed to open MSI database: $resolvedPath"
}

function Get-MsiProperty {
  param(
    [Parameter(Mandatory = $true)]
    $Database,
    [Parameter(Mandatory = $true)]
    [string]$Name,
    [Parameter(Mandatory = $true)]
    [System.Reflection.BindingFlags]$InvokeMethod,
    [Parameter(Mandatory = $true)]
    [System.Reflection.BindingFlags]$GetProperty
  )

  $escapedName = $Name.Replace("'", "''")
  $query = "SELECT ``Value`` FROM ``Property`` WHERE ``Property`` = '$escapedName'"
  $view = $Database.GetType().InvokeMember(
    'OpenView',
    $InvokeMethod,
    $null,
    $Database,
    @($query)
  )
  if ($null -eq $view) {
    throw "Failed to open MSI Property view for '$Name'"
  }
  $view.GetType().InvokeMember(
    'Execute',
    $InvokeMethod,
    $null,
    $view,
    $null
  ) | Out-Null
  $record = $view.GetType().InvokeMember(
    'Fetch',
    $InvokeMethod,
    $null,
    $view,
    $null
  )
  if ($null -eq $record) {
    throw "MSI property '$Name' was not found"
  }
  $value = $record.GetType().InvokeMember(
    'StringData',
    $GetProperty,
    $null,
    $record,
    @(1)
  )
  if ([string]::IsNullOrWhiteSpace([string]$value)) {
    throw "MSI property '$Name' is empty"
  }
  Write-Host "MSI property $Name=$value"
  return [string]$value
}

$readArgs = @{
  Database = $database
  InvokeMethod = $invokeMethod
  GetProperty = $getProperty
}
$productName = Get-MsiProperty @readArgs -Name 'ProductName'
$manufacturer = Get-MsiProperty @readArgs -Name 'Manufacturer'
$upgradeCode = Get-MsiProperty @readArgs -Name 'UpgradeCode'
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
