# Enumerate BLE devices the Windows way (AQS selector) and try FromIdAsync,
# which grants an app-scoped device object (FromBluetoothAddressAsync gives a
# restricted view for paired devices -> AccessDenied on vendor services).
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Runtime.WindowsRuntime | Out-Null

$asTaskGeneric = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
    $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and
    $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1'
})[0]

function Await($op, [Type]$resultType) {
    $m = $asTaskGeneric.MakeGenericMethod($resultType)
    $task = $m.Invoke($null, @($op))
    $task.Wait(15000) | Out-Null
    if ($task.IsFaulted) { throw $task.Exception.InnerException.Message }
    $task.Result
}

[Windows.Devices.Bluetooth.BluetoothLEDevice, Windows.Devices.Bluetooth, ContentType = WindowsRuntime] | Out-Null
[Windows.Devices.Enumeration.DeviceInformation, Windows.Devices.Enumeration, ContentType = WindowsRuntime] | Out-Null

$sel = [Windows.Devices.Bluetooth.BluetoothLEDevice]::GetDeviceSelectorFromBluetoothAddress([UInt64]::Parse('CC14B01E960E', [System.Globalization.NumberStyles]::HexNumber))
Write-Host ("selector(address) = {0}" -f $sel)
$infos = Await ([Windows.Devices.Enumeration.DeviceInformation]::FindAllAsync($sel)) ([Windows.Devices.Enumeration.DeviceInformationCollection])
Write-Host ("matches = {0}" -f @($infos).Count)
foreach ($i in $infos) { Write-Host ("  id={0}  name='{1}'" -f $i.Id, $i.Name) }

$sel2 = [Windows.Devices.Bluetooth.BluetoothLEDevice]::GetDeviceSelectorFromPairingState($true)
Write-Host ("selector(paired) = {0}" -f $sel2)
$infos2 = Await ([Windows.Devices.Enumeration.DeviceInformation]::FindAllAsync($sel2)) ([Windows.Devices.Enumeration.DeviceInformationCollection])
Write-Host ("paired count = {0}" -f @($infos2).Count)
foreach ($i in $infos2) {
    if ($i.Id -notmatch 'CC14B01E960E') { continue }
    Write-Host ("  paired id={0}" -f $i.Id)
}
