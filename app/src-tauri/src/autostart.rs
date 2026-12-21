//! 开机自启（需求 2 的「开机」部分）。
//!
//! Windows 上写 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`，值名 `EDC-Next`，
//! 数据是可执行文件的绝对路径。用 HKCU 而不是 HKLM：不需要管理员权限，卸载只管当前用户。
//!
//! 非 Windows 平台没有等价物（Android 由系统「自启动」权限控制，应用无权写），
//! 因此返回明确的错误而不是假装成功——见项目约定「静默 no-op 是缺陷」。

/// 打开/关闭开机自启。`enabled=false` 时删除值（删不到也算成功，幂等）。
#[cfg(windows)]
pub fn apply(enabled: bool) -> Result<(), String> {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_SET_VALUE};
    use winreg::RegKey;

    const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const VALUE_NAME: &str = "EDC-Next";

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);

    if enabled {
        let exe = std::env::current_exe()
            .map_err(|e| format!("取当前程序路径失败：{e}"))?;
        // 用引号包住路径：路径里有空格时否则会被 Windows 当成多个参数。
        let value = format!("\"{}\"", exe.display());
        // 全新用户配置里 Run 键可能根本不存在（CI runner 就是这种情况），
        // 这时要建出来，不能直接报错。
        let key = match hkcu.open_subkey_with_flags(RUN_KEY, KEY_SET_VALUE) {
            Ok(k) => k,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => hkcu
                .create_subkey(RUN_KEY)
                .map(|(k, _)| k)
                .map_err(|e| format!("创建注册表 Run 键失败：{e}"))?,
            Err(e) => return Err(format!("打开注册表 Run 键失败：{e}")),
        };
        key.set_value(VALUE_NAME, &value)
            .map_err(|e| format!("写开机自启注册表失败：{e}"))
    } else {
        let key = match hkcu.open_subkey_with_flags(RUN_KEY, KEY_SET_VALUE) {
            Ok(k) => k,
            // 键都不存在，自然也没有要删的值：目的已达成。
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(format!("打开注册表 Run 键失败：{e}")),
        };
        match key.delete_value(VALUE_NAME) {
            Ok(()) => Ok(()),
            // 值本来就不存在：目的已达成，不算错误。
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("删除开机自启注册表失败：{e}")),
        }
    }
}

/// 当前是否已设置开机自启（读注册表，而不是读我们自己的配置文件——
/// 后者可能与真实状态不一致，用户可能用别的工具删掉了这个值）。
///
/// 只看「值存在」是不够的：程序换过安装目录、或旧版本写的是另一个 exe 路径时，
/// 值仍然在、开机却启动不了。所以这里比对路径，指向别的程序就当没开。
#[cfg(windows)]
pub fn is_enabled() -> bool {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const VALUE_NAME: &str = "EDC-Next";

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let Ok(key) = hkcu.open_subkey(RUN_KEY) else {
        return false;
    };
    let Ok(raw) = key.get_value::<String, _>(VALUE_NAME) else {
        return false;
    };
    let recorded = raw.trim().trim_matches('"');
    let Ok(current) = std::env::current_exe() else {
        // 读不到自己路径时只能退化成「值存在即认为开着」，不谎报关闭。
        return true;
    };
    recorded.eq_ignore_ascii_case(&current.display().to_string())
}

#[cfg(not(windows))]
pub fn apply(enabled: bool) -> Result<(), String> {
    if enabled {
        Err("当前平台未实现开机自启：Android 的自启动由系统权限控制，应用无权写".into())
    } else {
        Ok(())
    }
}

#[cfg(not(windows))]
pub fn is_enabled() -> bool {
    false
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    /// 只在「本来就是关」的机器上跑，避免改动用户真实设置。
    #[test]
    fn disabling_when_already_off_is_a_noop() {
        if is_enabled() {
            eprintln!("跳过：本机已开启开机自启，测试不改用户设置");
            return;
        }
        let result = apply(false);
        if let Err(e) = &result {
            // CI runner 的 HKCU 可能禁止写 Run 键；这不是幂等逻辑的问题。
            if e.contains("拒绝访问") || e.contains("Access is denied") {
                eprintln!("跳过：当前账户无权写 HKCU Run 键（{e}）");
                return;
            }
        }
        assert!(result.is_ok(), "已经关着时再关一次必须成功（幂等）：{result:?}");
        assert!(!is_enabled());
    }
}
