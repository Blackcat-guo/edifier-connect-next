# Real round-trip over direct GATT (WinRT), no advertising needed.
# Sends read-only queries (0xD8 caps / 0xCC anc / 0xD0 battery / 0x91 hd / 0x48 ldac)
# and prints every raw notification so the Rust port can be checked byte-for-byte.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Runtime.WindowsRuntime | Out-Null

$script:asTaskGeneric = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
    $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and
    $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1'
})[0]
$script:asTaskAction = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {
    $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and
    $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncAction'
})[0]

function Await($op, [Type]$resultType) {
    $m = $script:asTaskGeneric.MakeGenericMethod($resultType)
    $task = $m.Invoke($null, @($op))
    $task.Wait(15000) | Out-Null
    if ($task.IsFaulted) { throw $task.Exception.InnerException.Message }
    $task.Result
}

function AwaitAction($op) {
    $task = $script:asTaskAction.Invoke($null, @($op))
    $task.Wait(15000) | Out-Null
    if ($task.IsFaulted) { throw $task.Exception.InnerException.Message }
}

[Windows.Devices.Bluetooth.BluetoothLEDevice, Windows.Devices.Bluetooth, ContentType = WindowsRuntime] | Out-Null
[Windows.Devices.Bluetooth.BluetoothCacheMode, Windows.Devices.Bluetooth, ContentType = WindowsRuntime] | Out-Null
[Windows.Devices.Bluetooth.GenericAttributeProfile.GattCharacteristic, Windows.Devices.Bluetooth, ContentType = WindowsRuntime] | Out-Null
[Windows.Devices.Bluetooth.GenericAttributeProfile.GattSession, Windows.Devices.Bluetooth, ContentType = WindowsRuntime] | Out-Null
[Windows.Storage.Streams.DataReader, Windows.Storage.Streams, ContentType = WindowsRuntime] | Out-Null

function ToHex([byte[]]$b) { ($b | ForEach-Object { $_.ToString('X2') }) -join '' }

function Checksum([byte[]]$body) {
    $sum = 0x2019
    foreach ($x in $body) { $sum = ($sum + $x) -band 0xFFFF }
    return $sum
}

$addr = [UInt64]::Parse('CC14B01E960E', [System.Globalization.NumberStyles]::HexNumber)
$dev = Await ([Windows.Devices.Bluetooth.BluetoothLEDevice]::FromBluetoothAddressAsync($addr)) ([Windows.Devices.Bluetooth.BluetoothLEDevice])
if ($null -eq $dev) { Write-Host 'RESULT: device null'; exit 1 }
Write-Host ("device = '{0}' status={1}" -f $dev.Name, $dev.ConnectionStatus)

# WinRT needs a maintained GATT session before characteristic enumeration works.
$session = Await ([Windows.Devices.Bluetooth.GenericAttributeProfile.GattSession]::FromDeviceIdAsync($dev.BluetoothDeviceId)) ([Windows.Devices.Bluetooth.GenericAttributeProfile.GattSession])
if ($session) {
    $session.MaintainConnection = $true
    Write-Host ("gatt session canMaintain={0} status={1}" -f $session.CanMaintainConnection, $session.SessionStatus)
}

$svcRes = Await $dev.GetGattServicesAsync([Windows.Devices.Bluetooth.BluetoothCacheMode]::Uncached) ([Windows.Devices.Bluetooth.GenericAttributeProfile.GattDeviceServicesResult])
Write-Host ("services status = {0} count = {1}" -f $svcRes.Status, @($svcRes.Services).Count)
$svc = $svcRes.Services | Where-Object { $_.Uuid -eq ([Guid]'48097901-1a48-11e9-ab14-d663bd873d93') }
if ($null -eq $svc) { Write-Host 'RESULT: vendor service missing'; exit 1 }
Write-Host ("vendor svc = {0}" -f $svc.Uuid)

$chrRes = Await $svc.GetCharacteristicsAsync([Windows.Devices.Bluetooth.BluetoothCacheMode]::Uncached) ([Windows.Devices.Bluetooth.GenericAttributeProfile.GattCharacteristicsResult])
Write-Host ("characteristics status = {0} count = {1}" -f $chrRes.Status, @($chrRes.Characteristics).Count)
if (@($chrRes.Characteristics).Count -eq 0) {
    # Paired vendor services are usually bound to a device interface; the generic
    # enumeration returns AccessDenied and you must open the service by interface id.
    Write-Host 'fallback: open vendor service via device interface id'
    $sel = [Windows.Devices.Bluetooth.GenericAttributeProfile.GattDeviceService]::GetDeviceSelectorFromUuid([Guid]'48097901-1a48-11e9-ab14-d663bd873d93')
    $infos = Await ([Windows.Devices.Enumeration.DeviceInformation]::FindAllAsync($sel)) ([Windows.Devices.Enumeration.DeviceInformationCollection])
    Write-Host ("interface candidates = {0}" -f @($infos).Count)
    foreach ($info in $infos) {
        Write-Host ("   id = {0}" -f $info.Id)
        $svc2 = Await ([Windows.Devices.Bluetooth.GenericAttributeProfile.GattDeviceService]::FromIdAsync($info.Id)) ([Windows.Devices.Bluetooth.GenericAttributeProfile.GattDeviceService])
        if ($null -eq $svc2) { continue }
        $chrRes = Await $svc2.GetCharacteristicsAsync([Windows.Devices.Bluetooth.BluetoothCacheMode]::Uncached) ([Windows.Devices.Bluetooth.GenericAttributeProfile.GattCharacteristicsResult])
        Write-Host ("   chars status = {0} count = {1}" -f $chrRes.Status, @($chrRes.Characteristics).Count)
        if (@($chrRes.Characteristics).Count -gt 0) { break }
    }
}
foreach ($c in $chrRes.Characteristics) {
    Write-Host ("   chr {0} props={1}" -f $c.Uuid, $c.CharacteristicProperties)
}
$notify = $chrRes.Characteristics | Where-Object { $_.Uuid -eq ([Guid]'48090001-1a48-11e9-ab14-d663bd873d93') }
$wchr = $chrRes.Characteristics | Where-Object { $_.Uuid -eq ([Guid]'48090002-1a48-11e9-ab14-d663bd873d93') }
if ($null -eq $notify -or $null -eq $wchr) { Write-Host 'RESULT: notify/write characteristic missing'; exit 1 }

$script:rx = New-Object 'System.Collections.Concurrent.ConcurrentQueue[string]'
$handler = [Windows.Devices.Bluetooth.GenericAttributeProfile.TypedEventHandler[Windows.Devices.Bluetooth.GenericAttributeProfile.GattCharacteristic, Windows.Devices.Bluetooth.GenericAttributeProfile.GattValueChangedEventArgs]] {
    param($c, $e)
    $reader = [Windows.Storage.Streams.DataReader]::FromBuffer($e.CharacteristicValue)
    $n = $e.CharacteristicValue.Length
    $bytes = New-Object 'byte[]' $n
    $reader.ReadBytes($bytes)
    $script:rx.Enqueue((ToHex $bytes))
}
$null = $notify.add_ValueChanged($handler)

AwaitAction ($notify.WriteClientCharacteristicConfigurationDescriptorAsync([Windows.Devices.Bluetooth.GenericAttributeProfile.GattClientCharacteristicConfigurationDescriptorValue]::Notify))
Write-Host 'subscribed (CCCD notify)'
Start-Sleep -Milliseconds 300

function Ask([string]$label, [byte]$opcode, [byte[]]$payload) {
    $body = [byte[]](0xAA, (1 + $payload.Length), $opcode) + $payload
    $sum = Checksum $body
    $frame = $body + [byte[]](($sum -shr 8) -band 0xFF, $sum -band 0xFF)
    $writer = New-Object Windows.Storage.Streams.DataWriter
    $writer.WriteBytes($frame)
    $buf = $writer.DetachBuffer()
    $res = Await ($wchr.WriteValueWithResultAsync($buf)) ([Windows.Devices.Bluetooth.GenericAttributeProfile.GattWriteResult])
    Write-Host ("TX {0,-8} {1}   write={2}" -f $label, (ToHex $frame), $res.Status)
    Start-Sleep -Milliseconds 1200
    $got = @()
    $s = $null
    while ($script:rx.TryDequeue([ref]$s)) { $got += $s; $s = $null }
    if ($got.Count -eq 0) { Write-Host ("RX {0,-8} none" -f $label) }
    foreach ($g in $got) { Write-Host ("RX {0,-8} {1}" -f $label, $g) }
}

Ask 'caps' 0xD8 ([byte[]]@())
Ask 'anc' 0xCC ([byte[]]@())
Ask 'battery' 0xD0 ([byte[]]@())
Ask 'hdcodec' 0x91 ([byte[]]@())
Ask 'ldac' 0x48 ([byte[]]@())

$null = $notify.remove_ValueChanged($handler)
Write-Host 'DONE (no write-side settings were sent)'
