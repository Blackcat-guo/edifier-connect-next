//! 诊断/实验：让耳机「释放经典蓝牙音频连接」，好让它在有线（USB 音频）时恢复 BLE 广播。
//!
//! 背景（本机实测）：耳机插着 USB 线、经典链路在（A2DP 在播）时**不广播 LE**，
//! 此时 BLE GATT 连不上；它一旦广播，GATT 就能连（2026-10-22 19:04 实测 0xD8 有回包）。
//! 所以「有线时用 BLE 控制」的关键前置动作 = 把经典音频服务停掉（音频本来就走 USB）。
//!
//! 用法：`cargo run -q -p winble --bin unlink -- CC:14:BC:1E:96:0E`（只看状态）
//!       `cargo run -q -p winble --bin unlink -- CC:14:BC:1E:96:0E --disable`

use windows::Win32::Devices::Bluetooth::{
    BluetoothFindFirstRadio, BluetoothFindRadioClose, BluetoothGetDeviceInfo,
    BluetoothSetServiceState, BLUETOOTH_DEVICE_INFO, BLUETOOTH_FIND_RADIO_PARAMS,
};
use windows::Win32::Foundation::{CloseHandle, HANDLE};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(mac) = args.iter().find_map(|s| winble::parse_mac(s)) else {
        println!("用法：unlink <MAC> [--disable]");
        return;
    };
    let disable = args.iter().any(|s| s == "--disable");
    let enable = args.iter().any(|s| s == "--enable");

    unsafe {
        let params = BLUETOOTH_FIND_RADIO_PARAMS {
            dwSize: std::mem::size_of::<BLUETOOTH_FIND_RADIO_PARAMS>() as u32,
        };
        let mut radio = HANDLE::default();
        let find = match BluetoothFindFirstRadio(&params, &mut radio) {
            Ok(h) => h,
            Err(e) => {
                println!("[RADIO] 没有可用蓝牙无线电：{e}");
                return;
            }
        };

        let mut info = BLUETOOTH_DEVICE_INFO {
            dwSize: std::mem::size_of::<BLUETOOTH_DEVICE_INFO>() as u32,
            ..Default::default()
        };
        info.Address.Anonymous.ullLong = mac;
        let hr = BluetoothGetDeviceInfo(Some(radio), &mut info);
        if hr != 0 {
            println!("[DEV] BluetoothGetDeviceInfo 错误码 {hr}");
        } else {
            let name = String::from_utf16_lossy(
                &info.szName[..info.szName.iter().position(|c| *c == 0).unwrap_or(0)],
            );
            println!(
                "[DEV] {name} fConnected={} fRemembered={} fAuthenticated={}",
                info.fConnected.as_bool(),
                info.fRemembered.as_bool(),
                info.fAuthenticated.as_bool()
            );

            if disable || enable {
                // 0x110B=A2DP Source / 0x110E=AVRCP 控制 / 0x111E=HFP / 0x1108=HSP
                for (label, full) in [
                    ("A2DP-Source", 0x0000_110B_0000_1000_8000_0080_5F9B_34FBu128),
                    ("AVRCP-CT", 0x0000_110E_0000_1000_8000_0080_5F9B_34FBu128),
                    ("HFP-HF", 0x0000_111E_0000_1000_8000_0080_5F9B_34FBu128),
                    ("A2DP-Snk", 0x0000_110B_0000_1000_8000_0080_5F9B_34FBu128),
                    ("A2DP-Src", 0x0000_110A_0000_1000_8000_0080_5F9B_34FBu128),
                    ("HSP-HS", 0x0000_1108_0000_1000_8000_0080_5F9B_34FBu128),
                    ("Headset-AG", 0x0000_1112_0000_1000_8000_0080_5F9B_34FBu128),
                    ("Handsfree-AG", 0x0000_111F_0000_1000_8000_0080_5F9B_34FBu128),
                ] {
                    let g = windows::core::GUID::from_u128(full);
                    let st = BluetoothSetServiceState(Some(radio), &info, &g, if enable { 1 } else { 0 });
                    println!("[DISABLE] {label} -> {st:?}");
                }
                let hr2 = BluetoothGetDeviceInfo(Some(radio), &mut info);
                if hr2 == 0 {
                    println!("[AFTER] fConnected={}", info.fConnected.as_bool());
                }
            }
        }

        let _ = BluetoothFindRadioClose(find);
        let _ = CloseHandle(radio);
    }
}
