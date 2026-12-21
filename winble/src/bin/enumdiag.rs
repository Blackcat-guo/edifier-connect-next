//! 诊断：WinRT 设备枚举本身是否可用（区分「枚举坏」与「设备不在」）。
//!
//! 用法：`cargo run -q -p winble --bin enumdiag`

use windows::Devices::Bluetooth::BluetoothLEDevice;
use windows::Devices::Enumeration::DeviceInformation;
use windows_future::{AsyncStatus, IAsyncOperation};

/// 等一个 WinRT 异步操作完成（WinRT 的 future 不是 Send，不能在多线程运行时里 await）。
async fn wait<T>(op: IAsyncOperation<T>) -> windows::core::Result<T>
where
    T: windows::core::RuntimeType + 'static,
{
    loop {
        match op.Status() {
            Ok(AsyncStatus::Completed) => return op.GetResults(),
            Ok(AsyncStatus::Error) => return Err(op.ErrorCode().unwrap_or_default().into()),
            Ok(AsyncStatus::Canceled) => {
                return Err(windows::core::Error::from(windows::Win32::Foundation::E_ABORT))
            }
            _ => tokio::time::sleep(std::time::Duration::from_millis(20)).await,
        }
    }
}

fn show(tag: &str, list: windows::core::Result<windows::Devices::Enumeration::DeviceInformationCollection>) {
    match list {
        Ok(list) => match list.Size() {
            Ok(n) => {
                println!("[{tag}] {n} 条");
                for i in 0..n.min(20) {
                    if let Ok(di) = list.GetAt(i) {
                        let id = di.Id().map(|s| s.to_string()).unwrap_or_default();
                        let name = di.Name().map(|s| s.to_string()).unwrap_or_default();
                        println!("   - {name} <{id}>");
                    }
                }
            }
            Err(e) => println!("[{tag}] Size 失败：{e}"),
        },
        Err(e) => println!("[{tag}] 枚举失败：{e}"),
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    println!(
        "[selector] {:?}",
        BluetoothLEDevice::GetDeviceSelector()
            .map(|s| s.to_string())
            .map_err(|e| e.to_string())
    );

    let all = match DeviceInformation::FindAllAsync() {
        Ok(op) => wait(op).await,
        Err(e) => Err(e),
    };
    show("FindAllAsync()", all);

    match BluetoothLEDevice::GetDeviceSelector() {
        Ok(sel) => {
            let r = match DeviceInformation::FindAllAsyncAqsFilter(&sel) {
                Ok(op) => wait(op).await,
                Err(e) => Err(e),
            };
            show("LE 全量 AQS", r);
        }
        Err(e) => println!("[LE 全量] 取选择器失败：{e}"),
    }

    match BluetoothLEDevice::GetDeviceSelectorFromPairingState(true) {
        Ok(sel) => {
            let r = match DeviceInformation::FindAllAsyncAqsFilter(&sel) {
                Ok(op) => wait(op).await,
                Err(e) => Err(e),
            };
            show("LE 已配对 AQS", r);
        }
        Err(e) => println!("[LE 已配对] 取选择器失败：{e}"),
    }
}
