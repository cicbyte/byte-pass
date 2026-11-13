//! 把应用图标嵌进 Windows 可执行文件资源，任务栏与资源管理器才显示它
//! （GPUI 的 Windows 后端按资源 ID 1 加载窗口类图标）。

fn main() {
    #[cfg(target_os = "windows")]
    {
        println!("cargo:rerun-if-changed=assets/icon.ico");
        println!("cargo:rerun-if-changed=app.rc");
        embed_resource::compile("app.rc", embed_resource::NONE)
            .manifest_optional()
            .unwrap();
    }
}
