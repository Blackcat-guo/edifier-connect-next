Add-Type -AssemblyName System.Runtime.WindowsRuntime | Out-Null
$g = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object { $_.Name -eq "AsTask" -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq "IAsyncOperation``1" })[0]
function Await($op,[Type]$t){ $m=$g.MakeGenericMethod($t); $task=$m.Invoke($null,@($op)); $task.Wait(10000)|Out-Null; if($task.IsFaulted){throw $task.Exception.InnerException.Message}; $task.Result }
[Windows.Devices.Bluetooth.BluetoothLEDevice, Windows.Devices.Bluetooth, ContentType = WindowsRuntime] | Out-Null
[Windows.Devices.Enumeration.DeviceInformation, Windows.Devices.Enumeration, ContentType = WindowsRuntime] | Out-Null
$a=[UInt64]::Parse("CC14B01E960E",[System.Globalization.NumberStyles]::HexNumber)
$d = Await ([Windows.Devices.Bluetooth.BluetoothLEDevice]::FromBluetoothAddressAsync($a)) ([Windows.Devices.Bluetooth.BluetoothLEDevice])
$di = $d.DeviceInformation
"name=$($di.Name) isPaired=$($di.IsPaired) isEnabled=$($di.IsEnabled) kind=$($di.Kind)"
"pairing.canPair=$($di.Pairing.CanPair) isPaired=$($di.Pairing.IsPaired) protection=$($di.Pairing.ProtectionLevel)"
