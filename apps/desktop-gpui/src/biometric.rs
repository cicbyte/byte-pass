//! Windows Hello 快速解锁
//!
//! 实现方式与 1Password / Bitwarden 桌面版一致：
//! - 主密码解锁后，把 Argon2id 派生密钥用 DPAPI（用户级）加密存到本地；
//! - 快速解锁时弹 Windows Hello（指纹/人脸/PIN）验证，通过后解封密钥恢复会话。
//! 指纹本身不参与解密，封存副本受 Windows 账户 + Hello 在场验证保护。

use byte_pass_core::vault;
use std::fs;
use std::path::PathBuf;

#[cfg(windows)]
mod imp {
    use super::*;
    use windows061::core::{HSTRING, PCWSTR};
    use windows061::Security::Credentials::UI::{
        UserConsentVerificationResult, UserConsentVerifier, UserConsentVerifierAvailability,
    };
    use windows061::Win32::Foundation::LocalFree;
    use windows061::Win32::Security::Cryptography::{
        CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };

    impl Drop for HelloPrompt {
        fn drop(&mut self) {
            self.cancel();
        }
    }

    /// Windows Hello（指纹/人脸/PIN）是否可用
    pub fn hello_available() -> bool {
        match UserConsentVerifier::CheckAvailabilityAsync() {
            Ok(op) => matches!(op.get(), Ok(UserConsentVerifierAvailability::Available)),
            Err(_) => false,
        }
    }

    /// Hello 验证句柄：在 UI 线程发起（对话框依赖调用线程的消息泵），
    /// 用 [`HelloPrompt::poll`] 轮询结果，绝不阻塞等待（`.get()` 会死锁）。
    pub struct HelloPrompt {
        op: windows_future::IAsyncOperation<UserConsentVerificationResult>,
        /// 发起前已存在的弹窗进程——之后只前置新弹出的那个
        pub known_pids: Vec<u32>,
    }

    impl HelloPrompt {
        /// 在 UI 线程发起验证（非阻塞），对话框随即弹出
        pub fn begin(reason: &str) -> Result<Self, String> {
            let known_pids = crate::win32::credential_dialog_pids();
            let op = UserConsentVerifier::RequestVerificationAsync(&HSTRING::from(reason))
                .map_err(|e| format!("调用 Windows Hello 失败: {e}"))?;
            Ok(Self { op, known_pids })
        }

        /// 取消未完成的验证（弹窗随之关闭）
        fn cancel(&self) {
            let _ = self.op.Cancel();
        }

        /// 轮询一次：None = 还在验证
        pub fn poll(&self) -> Option<Result<bool, String>> {
            use windows_future::AsyncStatus;
            let status = match self.op.Status() {
                Ok(st) => st,
                Err(e) => return Some(Err(format!("Windows Hello 状态查询失败: {e}"))),
            };
            match status {
                AsyncStatus::Started => None,
                AsyncStatus::Completed => Some(
                    self.op
                        .GetResults()
                        .map(|r| r == UserConsentVerificationResult::Verified)
                        .map_err(|e| format!("Windows Hello 验证失败: {e}")),
                ),
                _ => Some(Err("Windows Hello 验证已取消或出错".into())),
            }
        }
    }

    /// DPAPI 加密（用户级，绑定当前 Windows 账户）
    fn dpapi_protect(plain: &[u8]) -> Result<Vec<u8>, String> {
        unsafe {
            let input = CRYPT_INTEGER_BLOB {
                cbData: plain.len() as u32,
                pbData: plain.as_ptr() as *mut u8,
            };
            let mut output = CRYPT_INTEGER_BLOB::default();
            CryptProtectData(
                &input,
                PCWSTR::null(),
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
            .map_err(|e| format!("DPAPI 加密失败: {e}"))?;
            let protected =
                std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
            LocalFree(Some(windows061::Win32::Foundation::HLOCAL(output.pbData as *mut _)));
            Ok(protected)
        }
    }

    /// DPAPI 解密
    fn dpapi_unprotect(protected: &[u8]) -> Result<Vec<u8>, String> {
        unsafe {
            let input = CRYPT_INTEGER_BLOB {
                cbData: protected.len() as u32,
                pbData: protected.as_ptr() as *mut u8,
            };
            let mut output = CRYPT_INTEGER_BLOB::default();
            CryptUnprotectData(
                &input,
                None,
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
            .map_err(|e| format!("DPAPI 解密失败（可能已更换 Windows 账户）: {e}"))?;
            let plain = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
            LocalFree(Some(windows061::Win32::Foundation::HLOCAL(output.pbData as *mut _)));
            Ok(plain)
        }
    }

    /// 封存主密钥：DPAPI 加密后写入 config/biometric/<保险库>.bin
    pub fn seal(vault_name: &str, key: &[u8]) -> Result<(), String> {
        let protected = dpapi_protect(key)?;
        let path = sealed_path(vault_name)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("创建目录失败: {e}"))?;
        }
        fs::write(&path, protected).map_err(|e| format!("写入封存文件失败: {e}"))
    }

    /// 解封主密钥（含 Windows Hello 在场验证）
    pub fn unseal(vault_name: &str) -> Result<Vec<u8>, String> {
        let path = sealed_path(vault_name)?;
        let protected = fs::read(&path).map_err(|_| "尚未启用快速解锁或封存数据已丢失".to_string())?;
        dpapi_unprotect(&protected)
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;

    pub fn hello_available() -> bool {
        false
    }

    pub struct HelloPrompt {
        pub known_pids: Vec<u32>,
    }
    impl HelloPrompt {
        pub fn begin(_reason: &str) -> Result<Self, String> {
            Err("快速解锁目前仅支持 Windows（Windows Hello）".to_string())
        }
        pub fn cancel(&self) {}

        pub fn poll(&self) -> Option<Result<bool, String>> {
            Some(Err("快速解锁目前仅支持 Windows（Windows Hello）".to_string()))
        }
    }

    pub fn seal(_vault_name: &str, _key: &[u8]) -> Result<(), String> {
        Err("快速解锁目前仅支持 Windows（Windows Hello）".to_string())
    }

    pub fn unseal(_vault_name: &str) -> Result<Vec<u8>, String> {
        Err("快速解锁目前仅支持 Windows（Windows Hello）".to_string())
    }
}

/// 封存文件路径：config/biometric/<安全化保险库名>.bin
fn sealed_path(vault_name: &str) -> Result<PathBuf, String> {
    Ok(vault::config_dir()
        .join("biometric")
        .join(format!("{}.bin", vault::sanitize_filename(vault_name))))
}

/// 是否已封存（即功能已启用）
pub fn is_sealed(vault_name: &str) -> bool {
    sealed_path(vault_name).map(|p| p.exists()).unwrap_or(false)
}

/// 删除封存（关闭功能 / 改密 / 删库时调用）
pub fn remove_sealed(vault_name: &str) {
    if let Ok(path) = sealed_path(vault_name) {
        let _ = fs::remove_file(path);
    }
}

pub use imp::{hello_available, seal, unseal, HelloPrompt};
