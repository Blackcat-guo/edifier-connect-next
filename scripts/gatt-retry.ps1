# Does the AccessDenied clear once the GATT link is actually up? Retry the same
# service object several times, and also try reading a characteristic directly.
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
[Windows.Devices.Bluetooth.GenericAttributeProfile.GattSession, Windows.Devices.Bluetooth, ContentType = WindowsRuntime] | Out-Null
[Windows.Devices.Bluetooth.GenericAttributeProfile.GattDeviceService, Windows.Devices.Bluetooth, ContentType = WindowsRuntime] | Out-Null

$addr = [UInt64]::Parse('CC14B01E960E', [System.Globalization.NumberStyles]::HexNumber)
$dev = Await ([Windows.Devices.Bluetooth.BluetoothLEDevice]::FromBluetoothAddressAsync($addr)) ([Windows.Devices.Bluetooth.BluetoothLEDevice])
Write-Host ("device = '{0}' status={1} deviceId={2}" -f $dev.Name, $dev.ConnectionStatus, $dev.BluetoothDeviceId.Id)

$session = Await ([Windows.Devices.Bluetooth.GenericAttributeProfile.GattSession]::FromDeviceIdAsync($dev.BluetoothDeviceId)) ([Windows.Devices.Bluetooth.GenericAttributeProfile.GattSession])
$session.MaintainConnection = $true
Start-Sleep -Milliseconds 800
Write-Host ("session status={0} maxPdu={1}" -f $session.SessionStatus, $session.MaxPduSize)

$vendor = [Guid]'48097901-1a48-11e9-ab14-d663bd873d93'
for ($i = 1; $i -le 5; $i++) {
    $svcRes = Await $dev.GetGattServicesAsync() ([Windows.Devices.Bluetooth.GenericAttributeProfile.GattDeviceServicesResult])
    $svc = $svcRes.Services | Where-Object { $_.Uuid -eq $vendor }
    if ($null -eq $svc) { Write-Host ("try {0}: vendor service absent (svcStatus={1})" -f $i, $svcRes.Status); Start-Sleep -Seconds 1; continue }
    $chrRes = Await $svc.GetCharacteristicsAsync() ([Windows.Devices.Bluetooth.GenericAttributeProfile.GattCharacteristicsResult])
    Write-Host ("try {0}: svcStatus={1} chars={2} count={3} devStatus={4}" -f $i, $svcRes.Status, $chrRes.Status, @($chrRes.Characteristics).Count, $dev.ConnectionStatus)
    if (@($chrRes.Characteristics).Count -gt 0) {
        foreach ($c in $chrRes.Characteristics) { Write-Host ("    chr {0} props={1}" -f $c.Uuid, $c.CharacteristicProperties) }
        break
    }
    Start-Sleep -Seconds 1
}
