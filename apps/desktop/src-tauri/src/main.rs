// Prevents additional console window on Windows, DO NOT REMOVE!!
// 无条件使用 windows 子系统：dev 构建同样不弹控制台黑窗（日志看 devtools）
#![windows_subsystem = "windows"]

fn main() {
    byte_pass_desktop_lib::run()
}
