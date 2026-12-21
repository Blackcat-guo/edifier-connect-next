const COMMANDS: &[&str] = &[
    "scan",
    "connect",
    "write",
    "drain",
    "disconnect",
    "status",
    "codecStatus",
    "bond",
    "notification",
];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).android_path("android").build();
}
