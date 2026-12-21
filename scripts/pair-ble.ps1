# Pair the BLE channel of the headset (Just Works / ConfirmOnly, auto-accepted),
# then check whether the vendor service becomes readable. Windows denies vendor
# GATT services to unpaired BLE devices, which is exactly our current state.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Runtime.WindowsRuntime | Out-Null

$g = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
    $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and
    $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1'
})[0]
function Await($op, [Type]$t) {
    $m = $g.MakeGenericMethod($t)
    $task = $m.Invoke($null, @($op))
    $task.Wait(30000) | Out-Null
    if ($task.IsFaulted) { throw $task.Exception.InnerException.Message }
    $task.Result
}

[Windows.Devices.Bluetooth.BluetoothLEDevice, Windows.Devices.Bluetooth, ContentType = WindowsRuntime] | Out-Null
[Windows.Devices.Enumeration.DeviceInformation, Windows.Devices.Enumeration, ContentType = WindowsRuntime] | Out-Null
[Windows.Devices.Enumeration.DevicePairingKinds, Windows.Devices.Enumeration, ContentType = WindowsRuntime] | Out-Null
[Windows.Devices.Enumeration.DevicePairingResult, Windows.Devices.Enumeration, ContentType = WindowsRuntime] | Out-Null
[Windows.Devices.Enumeration.DeviceInformationCustomPairing, Windows.Devices.Enumeration, ContentType = WindowsRuntime] | Out-Null

$a = [UInt64]::Parse('CC14B01E960E', [System.Globalization.NumberStyles]::HexNumber)
$dev = Await ([Windows.Devices.Bluetooth.BluetoothLEDevice]::FromBluetoothAddressAsync($a)) ([Windows.Devices.Bluetooth.BluetoothLEDevice])
$di = $dev.DeviceInformation
Write-Host ("before: name='{0}' isPaired={1} canPair={2}" -f $di.Name, $di.Pairing.IsPaired, $di.Pairing.CanPair)

$res = $null
try {
    $res = Await ($di.Pairing.PairAsync([Windows.Devices.Enumeration.DevicePairingProtectionLevel]::None)) ([Windows.Devices.Enumeration.DevicePairingResult])
    Write-Host ("simple pair status={0}" -f $res.Status)
}
catch {
    Write-Host ("simple pair threw: {0}" -f $_.Exception.Message)
}

if ($null -eq $res -or $res.Status -ne [Windows.Devices.Enumeration.DevicePairingResultStatus]::Paired) {
    $handler = [Windows.Foundation.TypedEventHandler[Windows.Devices.Enumeration.DeviceInformationCustomPairing, Windows.Devices.Enumeration.DevicePairingRequestedEventArgs]] {
        param($sender, $args)
        Write-Host ("  PairingRequested kind={0}" -f $args.PairingKind)
        $args.Accept()
    }
    $null = $di.Pairing.Custom.add_PairingRequested($handler)
    $res = Await ($di.Pairing.Custom.PairAsync(
            [Windows.Devices.Enumeration.DevicePairingKinds]::ConfirmOnly,
            [Windows.Devices.Enumeration.DevicePairingProtectionLevel]::None
        )) ([Windows.Devices.Enumeration.DevicePairingResult])
    Write-Host ("custom pair status={0}" -f $res.Status)
}
Write-Host ("pair status={0} protectionUsed={1}" -f $res.Status, $res.ProtectionLevelUsed)

Start-Sleep -Milliseconds 1500
$dev2 = Await ([Windows.Devices.Bluetooth.BluetoothLEDevice]::FromBluetoothAddressAsync($a)) ([Windows.Devices.Bluetooth.BluetoothLEDevice])
Write-Host ("after: name='{0}' isPaired={1} status={2}" -f $dev2.DeviceInformation.Name, $dev2.DeviceInformation.Pairing.IsPaired, $dev2.ConnectionStatus)

$svcRes = Await $dev2.GetGattServicesAsync() ([Windows.Devices.Bluetooth.GenericAttributeProfile.GattDeviceServicesResult])
$svc = $svcRes.Services | Where-Object { $_.Uuid -eq ([Guid]'48097901-1a48-11e9-ab14-d663bd873d93') }
if ($null -eq $svc) { Write-Host 'vendor service still absent'; exit 1 }
$chrRes = Await $svc.GetCharacteristicsAsync() ([Windows.Devices.Bluetooth.GenericAttributeProfile.GattCharacteristicsResult])
Write-Host ("chars status={0} count={1}" -f $chrRes.Status, @($chrRes.Characteristics).Count)
foreach ($c in $chrRes.Characteristics) { Write-Host ("   chr {0} props={1}" -f $c.Uuid, $c.CharacteristicProperties) }
