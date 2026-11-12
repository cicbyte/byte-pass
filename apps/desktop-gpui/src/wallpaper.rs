//! wallpaper —— 外观壁纸的全局状态（对齐 stores/wallpaper.ts + components/WallpaperSection.vue）。
//!
//! 分工同原版：
//! - 壁纸【文件】在数据目录 `wallpapers/`（增删查与成图流水线在 [`crate::wallpaper_files`]）；
//! - 壁纸【设置】（开关 / 选中 / 模糊 / 遮罩 / 面板透明度）在 `Prefs::wallpaper`，外壳落盘；
//! - 这里是两者之间的全局实体：持有一份设置镜像、文件列表、缩略图和当前壁纸的成品图（已模糊）。
//!   解码 / 模糊放后台线程，结果回 UI 线程；设置一变发 [`Event::Changed`]，外壳落盘并重刷窗口。
//!
//! 壁纸层 / 遮罩层由 [`Wallpaper::layers`] 给出，主窗口画在最底（AppLayout.vue 的 .wp-layer / .wp-mask）；
//! 悬浮卡片 / 弹幕窗不画（保持透明，见 AppLayout 对悬浮路由的说明）。
//! 面板半透明不用逐个改：壁纸态下调色板的四个基础底色按「面板透明度」半透明
//! （[`crate::theme::palette_for`]），相当于原版 derivation.css 的 color-mix。

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::*;

use crate::prefs::WallpaperPrefs;
use crate::wallpaper_files as files;

pub enum Event {
    /// 设置变了（外壳据此落盘 + 重新应用主题）
    Changed(WallpaperPrefs),
}

struct WallpaperGlobal(Entity<Wallpaper>);

impl Global for WallpaperGlobal {}

pub fn get(cx: &App) -> Option<Entity<Wallpaper>> {
    cx.try_global::<WallpaperGlobal>().map(|g| g.0.clone())
}

/// 建全局实体：列文件、校验选中项还在、取图。`data_dir` 为 None（数据目录没打开）= 无壁纸可用。
pub fn init(prefs: WallpaperPrefs, data_dir: Option<&Path>, cx: &mut App) -> Entity<Wallpaper> {
    let dir = data_dir.map(files::dir);
    let list = dir.as_deref().map(files::list).unwrap_or_default();
    // 选中的文件已经不在（手动清理过）：当作没选
    let prefs = if prefs.active_name.as_ref().is_some_and(|n| !list.contains(n)) {
        WallpaperPrefs { active_name: None, ..prefs }
    } else {
        prefs
    };
    let wp = cx.new(|cx| {
        let mut this = Wallpaper {
            prefs,
            dir,
            list,
            image: None,
            base: None,
            thumbs: HashMap::new(),
            failed: HashSet::new(),
            uploading: false,
            gen: 0,
            list_gen: 0,
            task: None,
            upload_task: None,
            thumb_task: None,
        };
        this.refresh(cx);
        this.load_thumbs(cx);
        this
    });
    cx.set_global(WallpaperGlobal(wp.clone()));
    wp
}

pub struct Wallpaper {
    prefs: WallpaperPrefs,
    /// 壁纸目录（数据目录没打开时为 None）
    dir: Option<PathBuf>,
    /// 文件名，修改时间倒序
    list: Vec<String>,
    /// 当前壁纸的成品图（已模糊）；None = 还在算 / 解不出
    image: Option<Arc<RenderImage>>,
    /// 已解码的底图（未模糊）：改模糊度时直接复用，不用重新解码
    base: Option<(String, image::RgbaImage)>,
    thumbs: HashMap<String, Arc<RenderImage>>,
    /// 解不出的文件（缩略图位留白，设置页给提示）
    failed: HashSet<String>,
    uploading: bool,
    /// 任务代数：选中项 / 模糊度一变就 +1，旧任务回来对不上号就丢
    gen: u64,
    /// 列表版本：增删文件后 +1，作废还在路上的缩略图
    list_gen: u64,
    /// 取图任务。与上传任务各占一个槽：放进同一个槽的话，上传途中换一张壁纸就会把上传任务挤掉
    /// （Task 一被丢就取消），「上传中」的状态再也回不去
    task: Option<Task<()>>,
    upload_task: Option<Task<()>>,
    thumb_task: Option<Task<()>>,
}

impl EventEmitter<Event> for Wallpaper {}

impl Wallpaper {
    pub fn prefs(&self) -> &WallpaperPrefs {
        &self.prefs
    }

    pub fn list(&self) -> &[String] {
        &self.list
    }

    pub fn thumb(&self, name: &str) -> Option<Arc<RenderImage>> {
        self.thumbs.get(name).cloned()
    }

    pub fn failed(&self, name: &str) -> bool {
        self.failed.contains(name)
    }

    pub fn uploading(&self) -> bool {
        self.uploading
    }

    /// 壁纸层 + 遮罩层（AppLayout 的 .wp-layer / .wp-mask：铺满、不裁边）。
    /// 遮罩色跟随明暗：深色压黑、浅色压白。没开、或图还没就绪时为空。
    pub fn layers(&self, dark: bool) -> Vec<AnyElement> {
        if !self.prefs.on() {
            return Vec::new();
        }
        let Some(image) = self.image.clone() else {
            return Vec::new();
        };
        let mask = if dark { hsla(0., 0., 0., self.prefs.mask) } else { hsla(0., 0., 1., self.prefs.mask) };
        vec![
            div().absolute().inset_0().child(img(image).size_full().object_fit(ObjectFit::Cover)).into_any_element(),
            div().absolute().inset_0().bg(mask).into_any_element(),
        ]
    }

    // ===== 设置（原版 store 的 setters；都即时生效并通知外壳）=====

    pub fn set_enabled(&mut self, v: bool, cx: &mut Context<Self>) {
        self.prefs.enabled = v;
        self.changed(cx);
    }

    /// 选中一张；原版 setActive 顺带打开开关
    pub fn pick(&mut self, name: &str, cx: &mut Context<Self>) {
        self.prefs.active_name = Some(name.to_string());
        self.prefs.enabled = true;
        self.changed(cx);
        self.refresh(cx);
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.prefs.active_name = None;
        self.changed(cx);
        self.refresh(cx);
    }

    pub fn set_blur(&mut self, v: u32, cx: &mut Context<Self>) {
        let v = v.min(40);
        if v == self.prefs.blur {
            return;
        }
        self.prefs.blur = v;
        self.changed(cx);
        self.refresh(cx);
    }

    pub fn set_mask(&mut self, v: f32, cx: &mut Context<Self>) {
        let v = v.clamp(0., 0.8);
        if (v - self.prefs.mask).abs() < f32::EPSILON {
            return;
        }
        self.prefs.mask = v;
        self.changed(cx);
    }

    pub fn set_panel_alpha(&mut self, v: f32, cx: &mut Context<Self>) {
        let v = v.clamp(0., 0.7);
        if (v - self.prefs.panel_alpha).abs() < f32::EPSILON {
            return;
        }
        self.prefs.panel_alpha = v;
        self.changed(cx);
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        cx.emit(Event::Changed(self.prefs.clone()));
        cx.notify();
    }

    // ===== 文件 =====

    /// 删除一张；删的是当前壁纸就一并取消选中（原版 onDelete）。失败原因给调用方提示
    pub fn delete(&mut self, name: &str, cx: &mut Context<Self>) -> Result<(), String> {
        let Some(dir) = &self.dir else {
            return Ok(());
        };
        files::delete(dir, name)?;
        self.list = files::list(dir);
        self.thumbs.remove(name);
        self.failed.remove(name);
        self.list_gen += 1;
        if self.prefs.active_name.as_deref() == Some(name) {
            self.prefs.active_name = None;
            self.changed(cx);
            self.refresh(cx);
        }
        self.load_thumbs(cx);
        cx.notify();
        Ok(())
    }

    /// 上传：验过的图片收进壁纸目录，刷新列表并设为当前（原版 onUpload）。
    /// 结果（成功 / 失败原因）经 `done` 回给调用方弹提示
    pub fn upload(&mut self, src: PathBuf, done: Rc<dyn Fn(Result<(), String>, &mut Window, &mut App)>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(dir) = self.dir.clone() else {
            return;
        };
        self.uploading = true;
        cx.notify();
        let win = window.window_handle();
        let copy_dir = dir.clone();
        self.upload_task = Some(cx.spawn(async move |this, cx| {
            let uploaded = cx.background_executor().spawn(async move { files::upload(&copy_dir, &src) }).await;
            let _ = win.update(cx, |_root, window, cx| {
                this.update(cx, |this, cx| {
                    this.uploading = false;
                    match &uploaded {
                        Ok(name) => {
                            this.list = files::list(&dir);
                            this.list_gen += 1;
                            this.load_thumbs(cx);
                            this.prefs.active_name = Some(name.clone());
                            this.prefs.enabled = true;
                            this.changed(cx);
                            this.refresh(cx);
                        }
                        Err(_) => cx.notify(),
                    }
                    done(uploaded.map(|_| ()), window, cx);
                })
                .ok();
            });
        }));
    }

    // ===== 取图 =====

    /// 按当前设置重取成品图（选中项 / 模糊度变了调用）。
    /// 重算期间旧图先留着顶上——拖模糊度时不能每一下都闪回纯色
    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.gen += 1;
        let gen = self.gen;
        let Some(name) = self.prefs.active_name.clone() else {
            self.image = None;
            self.base = None;
            self.task = None;
            return;
        };
        let path = self.dir.as_ref().map(|d| d.join(&name));
        let blur = self.prefs.blur;
        // 同一张图的底图还在：解码都省了，只重算模糊
        let base = self.base.as_ref().filter(|(n, _)| *n == name).map(|(_, b)| b.clone());
        self.task = Some(cx.spawn(async move |this, cx| {
            let out = cx
                .background_executor()
                .spawn(async move {
                    let base = match base {
                        Some(b) => Some(b),
                        None => path.as_deref().and_then(|p| files::load(p).ok()),
                    }?;
                    let blurred = files::blurred(&base, blur);
                    Some((base, blurred))
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                // 期间又改过设置：这份过期
                if this.gen != gen {
                    return;
                }
                this.task = None;
                this.failed.remove(&name);
                match out {
                    Some((base, blurred)) => {
                        this.image = Some(Arc::new(RenderImage::new(vec![image::Frame::new(blurred)])));
                        this.base = Some((name, base));
                    }
                    None => {
                        this.image = None;
                        this.base = None;
                        this.failed.insert(name);
                    }
                }
                cx.notify();
            });
        }));
    }

    /// 把还没有缩略图的文件挨个解出来（后台，解一个贴一个）
    fn load_thumbs(&mut self, cx: &mut Context<Self>) {
        let Some(dir) = self.dir.clone() else {
            return;
        };
        let todo: Vec<String> = self
            .list
            .iter()
            .filter(|n| !self.thumbs.contains_key(*n) && !self.failed.contains(*n))
            .cloned()
            .collect();
        if todo.is_empty() {
            return;
        }
        let gen = self.list_gen;
        self.thumb_task = Some(cx.spawn(async move |this, cx| {
            for name in todo {
                let path = dir.join(&name);
                let thumb = cx.background_executor().spawn(async move { files::thumb(&path).ok() }).await;
                let keep = this
                    .update(cx, |this, cx| {
                        if this.list_gen != gen {
                            return false;
                        }
                        match thumb {
                            Some(t) => {
                                this.thumbs.insert(name.clone(), Arc::new(RenderImage::new(vec![image::Frame::new(t)])));
                            }
                            None => {
                                this.failed.insert(name.clone());
                            }
                        }
                        cx.notify();
                        true
                    })
                    .unwrap_or(false);
                if !keep {
                    return;
                }
            }
            let _ = this.update(cx, |this, _| this.thumb_task = None);
        }));
    }
}
