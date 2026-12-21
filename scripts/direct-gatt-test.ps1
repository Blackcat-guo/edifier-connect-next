# Direct GATT connect experiment via WinRT (no advertising needed).
# Goal: check whether a paired BLE device can be reached while Windows holds its
# classic (A2DP) link. If yes, the app can control the headset while audio plays.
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
[Windows.Devices.Bluetooth.GenericAttributeProfile.GattDeviceServicesResult, Windows.Devices.Bluetooth, ContentType = WindowsRuntime] | Out-Null
[Windows.Devices.Bluetooth.GenericAttributeProfile.GattCharacteristicsResult, Windows.Devices.Bluetooth, ContentType = WindowsRuntime] | Out-Null

$addr = [UInt64]::Parse('CC14B01E960E', [System.Globalization.NumberStyles]::HexNumber)
Write-Host ("address = 0x{0:X12}" -f $addr)

$dev = Await ([Windows.Devices.Bluetooth.BluetoothLEDevice]::FromBluetoothAddressAsync($addr)) ([Windows.Devices.Bluetooth.BluetoothLEDevice])
if ($null -eq $dev) {
    Write-Host 'RESULT: FromBluetoothAddressAsync returned null (not paired / unavailable)'
    exit 1
}
Write-Host ("device  = '{0}'  ConnectionStatus={1}" -f $dev.Name, $dev.ConnectionStatus)

$svcRes = Await $dev.GetGattServicesAsync() ([Windows.Devices.Bluetooth.GenericAttributeProfile.GattDeviceServicesResult])
Write-Host ("services status = {0}  count = {1}" -f $svcRes.Status, $svcRes.Services.Count)
foreach ($s in $svcRes.Services) {
    Write-Host ("  svc {0}" -f $s.Uuid)
    $chrRes = Await $s.GetCharacteristicsAsync() ([Windows.Devices.Bluetooth.GenericAttributeProfile.GattCharacteristicsResult])
    foreach ($c in $chrRes.Characteristics) {
        Write-Host ("     chr {0} props={1}" -f $c.Uuid, $c.CharacteristicProperties)
    }
}
