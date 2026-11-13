//! 把应用图标嵌进 Windows 可执行文件资源，任务栏与资源管理器才显示它
//! （GPUI 的 Windows 后端按资源 ID 1 加载窗口类图标）；
//! 同时把 VitePress 文档构建产物拷到 exe 旁的 docs/，发布目录直接可用。

use std::path::{Path, PathBuf};

fn copy_dir(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let to = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir(&entry.path(), &to)?;
        } else {
            std::fs::copy(entry.path(), to)?;
        }
    }
    Ok(())
}

fn main() {
    #[cfg(target_os = "windows")]
    {
        println!("cargo:rerun-if-changed=assets/icon.ico");
        println!("cargo:rerun-if-changed=app.rc");
        embed_resource::compile("app.rc", embed_resource::NONE)
            .manifest_optional()
            .unwrap();
    }
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let docs_src = manifest_dir.join("../docs/.vitepress/dist");
    println!("cargo:rerun-if-changed=../docs/.vitepress/dist/index.html");
    if docs_src.join("index.html").exists() {
        if let Ok(out_dir) = std::env::var("OUT_DIR") {
            // OUT_DIR = target/<profile>/build/<pkg>/<hash>/out → 上四级即 <profile>（exe 所在）
            if let Some(profile_dir) = Path::new(&out_dir).ancestors().nth(4) {
                let _ = copy_dir(&docs_src, &profile_dir.join("docs"));
            }
        }
    }
}
