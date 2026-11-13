//! firewall —— 同步服务端口的 Windows 防火墙入站规则。
//!
//! 规则名固定为 `byte-pass-sync-{port}`：启动同步服务时幂等写入（先删同名旧规则再添加，
//! 不会重复堆积），并清掉系统为程序自动生成的入站阻止规则（之前误点「阻止」留下的）。
//! 当前进程非管理员时通过 UAC 提权执行一次脚本。其它平台为空实现。

/// 防火墙规则名前缀（固定，按端口区分，避免重复添加）
pub fn rule_name(port: u16) -> String {
    format!("byte-pass-sync-{port}")
}

/// 构造「允许 TCP 入站到该端口」的 netsh 参数（单独函数便于测试）
pub fn allow_args(rule: &str, port: u16) -> Vec<String> {
    vec![
        "advfirewall".into(),
        "firewall".into(),
        "add".into(),
        "rule".into(),
        format!("name={rule}"),
        "dir=in".into(),
        "action=allow".into(),
        "protocol=TCP".into(),
        format!("localport={port}"),
        "profile=any".into(),
        "enable=yes".into(),
    ]
}

/// 构造「删除同名规则」的 netsh 参数
pub fn delete_args(rule: &str) -> Vec<String> {
    vec![
        "advfirewall".into(),
        "firewall".into(),
        "delete".into(),
        "rule".into(),
        format!("name={rule}"),
    ]
}

/// 生成 PowerShell 脚本：删旧同名规则 → 清掉本程序的入站阻止规则 → 添加允许规则
pub fn build_script(rule: &str, port: u16, exe: &str) -> String {
    let add = allow_args(rule, port).join(" ");
    let del = delete_args(rule).join(" ");
    let exe_ps = exe.replace('\'', "''");
    format!(
        "$ErrorActionPreference='SilentlyContinue'; \
         netsh {del} | Out-Null; \
         Get-NetFirewallApplicationFilter | Where-Object {{ $_.Program -eq '{exe_ps}' }} | ForEach-Object {{ \
           $r = $_ | Get-NetFirewallRule; \
           if ($r.Direction -eq 'Inbound' -and $r.Action -eq 'Block') {{ $r | Remove-NetFirewallRule }} \
         }}; \
         netsh {add}; \
         exit $LASTEXITCODE"
    )
}

#[cfg(windows)]
mod imp {
    use super::*;
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const RUNAS: &str = "runas";

    /// 当前进程是否以管理员身份运行（`net session` 非管理员会失败）
    fn is_admin() -> bool {
        Command::new("net")
            .args(["session"])
            .creation_flags(CREATE_NO_WINDOW)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }

    /// 直接执行隐藏 PowerShell（已管理员时）
    fn run_script(script: &str) -> Result<(), String> {
        let out = Command::new("powershell")
            .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-WindowStyle", "Hidden", "-Command", script])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("无法执行 PowerShell：{e}"))?;
        if out.status.success() {
            return Ok(());
        }
        let msg = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(if msg.is_empty() {
            format!("PowerShell 退出码 {:?}", out.status.code())
        } else {
            msg
        })
    }

    /// 通过 UAC 提权运行隐藏 PowerShell，等待并取退出码
    fn run_script_elevated(script: &str) -> Result<(), String> {
        use windows::core::{HSTRING, PCWSTR};
        use windows::Win32::Foundation::CloseHandle;
        use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject, INFINITE};
        use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
        use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;

        let file = HSTRING::from("powershell.exe");
        let params = HSTRING::from(format!(
            "-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -Command \"{script}\""
        ));
        let verb = HSTRING::from(RUNAS);
        let mut info = SHELLEXECUTEINFOW {
            cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOCLOSEPROCESS,
            hwnd: Default::default(),
            lpVerb: PCWSTR(verb.as_ptr()),
            lpFile: PCWSTR(file.as_ptr()),
            lpParameters: PCWSTR(params.as_ptr()),
            lpDirectory: PCWSTR::null(),
            nShow: SW_HIDE.0 as i32,
            hInstApp: Default::default(),
            lpIDList: std::ptr::null_mut(),
            lpClass: PCWSTR::null(),
            hkeyClass: Default::default(),
            dwHotKey: 0,
            Anonymous: Default::default(),
            hProcess: Default::default(),
        };
        unsafe {
            ShellExecuteExW(&mut info)
                .map_err(|e| format!("请求管理员权限失败（已取消 UAC 或系统拒绝）：{e}"))?;
            if info.hProcess.is_invalid() {
                return Err("未获取到提权进程句柄".into());
            }
            WaitForSingleObject(info.hProcess, INFINITE);
            let mut code: u32 = 1;
            let _ = GetExitCodeProcess(info.hProcess, &mut code);
            let _ = CloseHandle(info.hProcess);
            if code == 0 {
                Ok(())
            } else {
                Err(format!("提权配置防火墙失败（退出码 {code}）"))
            }
        }
    }

    /// 同名规则是否已存在且启用（netsh show 退出码 0 = 规则存在；输出因系统语言/编码不同，
    /// 只看退出码不可靠地区分「已禁用」，这里只认退出码 + 规则名匹配）
    fn rule_present(rule: &str) -> bool {
        Command::new("netsh")
            .args(["advfirewall", "firewall", "show", "rule", &format!("name={rule}")])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map(|o| {
                if !o.status.success() {
                    return false;
                }
                let text = String::from_utf8_lossy(&o.stdout);
                text.contains(rule)
            })
            .unwrap_or(false)
    }

    /// 确保端口对局域网入站放行（幂等，按端口固定规则名；已存在则不重复弹 UAC）
    pub fn ensure_port_open(port: u16) -> Result<(), String> {
        let rule = rule_name(port);
        if rule_present(&rule) {
            return Ok(());
        }
        let exe = std::env::current_exe()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        let script = build_script(&rule, port, &exe);
        if is_admin() {
            run_script(&script)
        } else {
            run_script_elevated(&script)
        }
    }
}

#[cfg(not(windows))]
mod imp {
    /// 非 Windows 无防火墙步骤
    pub fn ensure_port_open(_port: u16) -> Result<(), String> {
        Ok(())
    }
}

pub use imp::ensure_port_open;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rule_name_is_fixed_per_port() {
        assert_eq!(rule_name(8765), "byte-pass-sync-8765");
        assert_eq!(rule_name(8765), rule_name(8765), "同名即幂等");
    }

    #[test]
    fn allow_args_include_port_and_profile() {
        let args = allow_args("byte-pass-sync-8765", 8765).join(" ");
        assert!(args.contains("name=byte-pass-sync-8765"));
        assert!(args.contains("localport=8765"));
        assert!(args.contains("protocol=TCP"));
        assert!(args.contains("action=allow"));
        assert!(args.contains("profile=any"));
    }

    #[test]
    fn script_deletes_then_adds_and_clears_block_rules() {
        let s = build_script("byte-pass-sync-8765", 8765, r"C:\Apps\byte-pass\byte-pass-gpui.exe");
        let del = s.find("firewall delete rule name=byte-pass-sync-8765").unwrap();
        let add = s.find("firewall add rule name=byte-pass-sync-8765").unwrap();
        assert!(del < add, "先删后加");
        assert!(s.contains("Remove-NetFirewallRule"), "清掉旧阻止规则");
        assert!(s.contains("C:\\Apps\\byte-pass\\byte-pass-gpui.exe"));
    }

    #[test]
    fn script_escapes_single_quote_in_path() {
        let s = build_script("r", 1, r"C:\A'B\app.exe");
        assert!(s.contains(r"C:\A''B\app.exe"));
    }
}
