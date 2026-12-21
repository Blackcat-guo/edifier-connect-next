//! 列出 Windows 已知的 BLE 端点（配对/曾连接过的 LE 设备）。
//! 用法：`cargo run -q -p probe --bin devs`

#[tokio::main]
async fn main() {
    let list = winble::list_known().await;
    if list.is_empty() {
        println!("Windows 没有任何已配对的 BLE 端点");
        return;
    }
    println!("共 {} 个：", list.len());
    for (mac, name) in list {
        println!("  {}  {:?}", winble::format_mac(mac), name);
    }
}
