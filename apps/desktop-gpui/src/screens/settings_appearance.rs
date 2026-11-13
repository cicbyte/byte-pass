//! appearance —— 设置 · 外观：主题（6 套配色预设）、壁纸、动画。
//!
//! 对齐 views/settings/components/AppearanceForm.vue + ThemePreviewCard.vue：
//! - 预览卡片永远用预设的深色变体渲染；
//! - 切换预设即时生效：回传 `AppearanceEvent::Theme`，外壳落盘并重刷窗口；明暗由导航栏右上角按钮切换。
//!
//! 壁纸页对齐 WallpaperSection.vue：文件与成品图在全局的 [`Wallpaper`] 实体里（上传 / 选中 / 删除 /
//! 三个滑块都改它），它发事件给外壳落盘；动画页对齐 AnimationForm.vue，偏好在本视图里编辑，
//! 改动整份回传（`AppearanceEvent::Motion`）。

use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

/// 外观分区对外事件（设置页转发给外壳落盘 / 重刷）
pub enum AppearanceEvent {
    /// 主题预设改动
    Theme(ThemeSelection),
    /// 动画偏好改动（壁纸改动走全局 Wallpaper 实体的事件）
    Motion(crate::prefs::MotionPrefs),
}
use crate::prefs::MotionPrefs;
use crate::style::*;
use crate::theme_colors::{self as tc, ThemeColors};
use crate::wallpaper::Wallpaper;
use crate::widgets::form::{segmented, switch, underline_tabs};
use crate::widgets::*;

/// 主题预设改动
#[derive(Clone)]
pub struct ThemeSelection {
    pub preset: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sub {
    Theme,
    Wallpaper,
    Animation,
}

pub struct AppearanceSection {
    sub: Sub,
    preset: String,
    /// 壁纸的全局状态（数据目录没打开时为 None）
    wallpaper: Option<Entity<Wallpaper>>,
    /// 动画偏好（对齐 useMotion 的 motionPrefs）：这里编辑，改动整份回传给外壳
    motion: MotionPrefs,
    // 壁纸三个滑块：模糊度 0~40、遮罩 0~80（%）、面板透明度 0~70（%）
    s_blur: Entity<SliderState>,
    s_mask: Entity<SliderState>,
    s_alpha: Entity<SliderState>,
    /// 悬停中的壁纸缩略图下标（删除钮只在悬停时出现）
    hover_tile: Option<usize>,
    /// 选图 / 上传任务
    wp_task: Option<Task<()>>,
    _subs: Vec<Subscription>,
}

impl EventEmitter<AppearanceEvent> for AppearanceSection {}

impl AppearanceSection {
    pub fn new(theme: ThemeSelection, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let preset = theme.preset;
        let mut subs = Vec::new();
        // 壁纸：状态在全局实体里，这里只订阅它的变化（成品图 / 缩略图到了要重画）
        let wallpaper = crate::wallpaper::get(cx);
        let wp = wallpaper.as_ref().map(|w| w.read(cx).prefs().clone()).unwrap_or_default();
        let s_blur = cx.new(|_| SliderState::new(0., 40., 1., wp.blur as f32));
        let s_mask = cx.new(|_| SliderState::new(0., 80., 1., (wp.mask * 100.).round()));
        let s_alpha = cx.new(|_| SliderState::new(0., 70., 1., (wp.panel_alpha * 100.).round()));
        subs.push(cx.subscribe_in(&s_blur, window, |this, _, ev: &SliderEvent, _, cx| this.on_wp_slider(0, ev, cx)));
        subs.push(cx.subscribe_in(&s_mask, window, |this, _, ev: &SliderEvent, _, cx| this.on_wp_slider(1, ev, cx)));
        subs.push(cx.subscribe_in(&s_alpha, window, |this, _, ev: &SliderEvent, _, cx| this.on_wp_slider(2, ev, cx)));
        if let Some(w) = &wallpaper {
            subs.push(cx.observe(w, |_, _, cx| cx.notify()));
        }
        Self {
            sub: Sub::Theme,
            preset,
            wallpaper,
            motion: crate::motion::prefs(cx),
            s_blur,
            s_mask,
            s_alpha,
            hover_tile: None,
            wp_task: None,
            _subs: subs,
        }
    }

    /// 预设回传：外壳落盘并按当前预设重刷
    fn push(&mut self, cx: &mut Context<Self>) {
        cx.emit(AppearanceEvent::Theme(ThemeSelection {
            preset: self.preset.clone(),
        }));
        cx.notify();
    }

    // ===== 事件 =====

    /// 场景注入用：直接切到指定子页签
    pub fn scene_sub(&mut self, ix: usize, cx: &mut Context<Self>) {
        self.sub = [Sub::Theme, Sub::Wallpaper, Sub::Animation][ix.min(2)];
        cx.notify();
    }

    fn on_sub(&mut self, ix: usize, cx: &mut Context<Self>) {
        self.sub = [Sub::Theme, Sub::Wallpaper, Sub::Animation][ix];
        cx.notify();
    }

    fn on_preset(&mut self, key: &'static str, cx: &mut Context<Self>) {
        self.preset = key.into();
        self.push(cx);
    }

    // ===== 版式 =====

    fn theme_tab(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = cx.palette();
        let preset = self.preset.clone();
        let mut grid = div().flex().flex_wrap().gap(px(12.));
        for def in tc::PRESETS.iter() {
            grid = grid.child(preview_card(
                &p,
                SharedString::from(format!("theme-card-{}", def.key)),
                def.label,
                &ThemeColors::preset(def.key, true),
                preset == def.key,
                cb0(cx, move |this, _, cx| this.on_preset(def.key, cx)),
            ));
        }

        div()
            .flex()
            .flex_col()
            .child(divider(&p, "配色方案"))
            .child(grid)
            .into_any_element()
    }

    // ===== 壁纸 =====

    fn wp_name(&self, ix: usize, cx: &App) -> Option<String> {
        self.wallpaper.as_ref().and_then(|w| w.read(cx).list().get(ix).cloned())
    }

    fn set_hover_tile(&mut self, ix: Option<usize>, cx: &mut Context<Self>) {
        if self.hover_tile != ix {
            self.hover_tile = ix;
            cx.notify();
        }
    }

    fn wp_toggle(&mut self, cx: &mut Context<Self>) {
        if let Some(w) = self.wallpaper.clone() {
            let on = w.read(cx).prefs().enabled;
            w.update(cx, |w, cx| w.set_enabled(!on, cx));
        }
    }

    fn wp_pick(&mut self, ix: usize, cx: &mut Context<Self>) {
        let name = self.wp_name(ix, cx);
        if let (Some(w), Some(name)) = (self.wallpaper.clone(), name) {
            w.update(cx, |w, cx| w.pick(&name, cx));
        }
    }

    fn wp_clear(&mut self, cx: &mut Context<Self>) {
        if let Some(w) = self.wallpaper.clone() {
            w.update(cx, |w, cx| w.clear(cx));
        }
    }

    fn wp_delete(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.wp_name(ix, cx);
        if let (Some(w), Some(name)) = (self.wallpaper.clone(), name) {
            let done = w.update(cx, |w, cx| w.delete(&name, cx));
            match done {
                Ok(()) => toast(window, cx, Toast::Success, "已删除"),
                Err(e) => toast(window, cx, Toast::Error, format!("删除失败：{e}")),
            }
        }
    }

    /// 拖滑块：改的是全局实体（它发事件给外壳；拖动中每一下都重算模糊，旧图先顶着不闪）
    fn on_wp_slider(&mut self, which: u8, ev: &SliderEvent, cx: &mut Context<Self>) {
        let v = match ev {
            SliderEvent::Change(v) | SliderEvent::Release(v) => *v,
        };
        if let Some(w) = self.wallpaper.clone() {
            w.update(cx, |w, cx| match which {
                0 => w.set_blur(v as u32, cx),
                1 => w.set_mask(v / 100., cx),
                _ => w.set_panel_alpha(v / 100., cx),
            });
        }
    }

    /// 选图上传（原版 onUpload）：验过的图收进壁纸目录并设为当前，提示「壁纸已设置」/ 失败原因
    fn wp_upload(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.wallpaper.as_ref().is_none_or(|w| w.read(cx).uploading()) {
            return;
        }
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("选择壁纸图片（PNG / JPG / WebP / GIF / BMP）".into()),
        });
        let win = window.window_handle();
        self.wp_task = Some(cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else { return };
            let Some(file) = paths.into_iter().next() else { return };
            let _ = win.update(cx, |_root, window, cx| {
                this.update(cx, |this, cx| this.start_upload(file, window, cx)).ok();
            });
        }));
    }

    /// 场景注入用：跳过系统文件对话框，直接上传指定文件（自检驱动不了原生的文件对话框）
    pub fn scene_upload(&mut self, src: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        self.start_upload(src, window, cx);
    }

    /// 验过的图收进壁纸目录并设为当前，提示「壁纸已设置」/ 失败原因
    fn start_upload(&mut self, file: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let Some(w) = self.wallpaper.clone() else { return };
        let done: Rc<dyn Fn(Result<(), String>, &mut Window, &mut App)> = Rc::new(|res, window, cx| match res {
            Ok(()) => toast(window, cx, Toast::Success, "壁纸已设置"),
            Err(e) => toast(window, cx, Toast::Error, format!("上传失败：{e}")),
        });
        w.update(cx, |w, cx| w.upload(file, done, window, cx));
    }

    /// 设置 · 外观 · 壁纸（对齐 WallpaperSection.vue）
    fn wallpaper_tab(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = cx.palette();
        let Some(wp) = self.wallpaper.clone() else {
            return self.placeholder(
                cx,
                "壁纸",
                IconName::Image,
                &[
                    "数据目录没有打开，壁纸不可用",
                    "壁纸文件存在数据目录的 wallpapers/ 下，随数据目录一起打开。",
                ],
            );
        };
        let (prefs, list, uploading) = {
            let w = wp.read(cx);
            (w.prefs().clone(), w.list().to_vec(), w.uploading())
        };
        // 「有壁纸」= 选中了一张。原版的 hasWallpaper 把开关也算进去，于是一关掉开关自己就被禁用、
        // 再也打不开（只能点缩略图救回来）；这里按提示文案的本意：关掉只是不显示，已选的还在
        let has = prefs.active_name.is_some();
        let controls_on = has && prefs.enabled;
        let bad: Vec<String> = list.iter().filter(|n| wp.read(cx).failed(n)).cloned().collect();

        let mut body = div().flex().flex_col().child(divider(&p, "壁纸"));
        body = body.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_4()
                .mb(px(16.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .child(text("启用壁纸").text_size(px(13.)).font_weight(FontWeight::MEDIUM).text_color(p.text_primary))
                        .child(
                            text("关闭后恢复纯色面板，已上传壁纸保留。")
                                .mt(px(3.))
                                .text_size(px(12.))
                                .line_height(relative(1.6))
                                .text_color(p.text_tertiary),
                        ),
                )
                .child(switch(&p, "wp-enable", prefs.enabled, true, !has, cb0(cx, |this, _, cx| this.wp_toggle(cx)))),
        );
        body = body.child(info_alert(&p, "壁纸说明", IconName::Info, wallpaper_tips(&p)).mb(px(16.)));

        // 缩略图网格：首格上传，其余按修改时间倒序
        let mut grid = div().flex().flex_wrap().gap(px(10.));
        grid = grid.child(
            div()
                .id("wp-upload")
                .flex()
                .flex_none()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(4.))
                .w(px(96.))
                .h(px(60.))
                .border_1()
                .border_dashed()
                .border_color(p.border_light)
                .rounded(px(RAD_MD))
                .text_size(px(12.))
                .line_height(relative(1.))
                .text_color(p.text_tertiary)
                .cursor_pointer()
                .when(uploading, |d| d.opacity(0.6))
                .hover(|s| s.border_color(p.primary_border))
                .on_mouse_down(MouseButton::Left, cx.listener(|this, _, window, cx| {
                    cx.stop_propagation();
                    this.wp_upload(window, cx);
                }))
                .child(icon(IconName::Plus, 12.))
                .child(if uploading { "上传中…" } else { "上传" }),
        );
        for (ix, name) in list.iter().enumerate() {
            let active = prefs.active_name.as_deref() == Some(name.as_str());
            let thumb = wp.read(cx).thumb(name);
            let show_del = self.hover_tile == Some(ix);
            let delete = div()
                .id(SharedString::from(format!("wp-del-{ix}")))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(20.))
                .rounded(px(RAD_SM))
                .bg(hsla(0., 0., 0., 0.55))
                .text_size(px(11.))
                .text_color(hsla(0., 0., 1., 1.))
                .cursor_pointer()
                // 铺在缩略图右上角；只有悬停这张缩略图时可见（看不见时也接得住鼠标）
                .absolute()
                .top(px(2.))
                .right(px(2.))
                .opacity(if show_del { 1. } else { 0. })
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.wp_delete(ix, window, cx);
                }))
                .child(icon(IconName::Trash, 11.));
            grid = grid.child(
                div()
                    .id(SharedString::from(format!("wp-tile-{ix}")))
                    .flex()
                    .flex_none()
                    .relative()
                    .overflow_hidden()
                    .w(px(96.))
                    .h(px(60.))
                    .border_1()
                    .border_color(p.border_light)
                    .rounded(px(RAD_MD))
                    .bg(p.bg_elevated)
                    .cursor_pointer()
                    .hover(|s| s.border_color(p.primary_border))
                    // 选中：主色 2px 外圈（box-shadow: 0 0 0 2px）
                    .when(active, |d| d.shadow(vec![BoxShadow::new(px(0.), px(0.), p.primary).spread_radius(px(2.))]))
                    .on_hover(cx.listener(move |this, hov: &bool, _, cx| this.set_hover_tile(hov.then_some(ix), cx)))
                    .when_some(thumb, |d, t| d.child(img(t).size_full().object_fit(ObjectFit::Cover)))
                    .child(delete)
                    .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.wp_pick(ix, cx);
                    })),
            );
        }
        body = body.child(grid);
        if !bad.is_empty() {
            body = body.child(
                text(format!("{} 张图无法解码（原生版暂不支持 AVIF 等格式）：{}", bad.len(), bad.join("、")))
                    .mt(px(8.))
                    .text_size(px(11.))
                    .line_height(relative(1.6))
                    .text_color(p.warning),
            );
        }

        let pct = |v: f32| format!("{}%", (v * 100.).round() as i32);
        let row = |label, state, id, val: String| wp_slider_row(&p, label, state, id, val, !controls_on);
        body = body.child(
            div()
                .flex()
                .flex_col()
                .mt(px(16.))
                .gap(px(6.))
                .child(row("模糊度", &self.s_blur, "wp-blur", format!("{}px", prefs.blur)))
                .child(row("遮罩浓度", &self.s_mask, "wp-mask", pct(prefs.mask)))
                .child(row("面板透明度", &self.s_alpha, "wp-alpha", pct(prefs.panel_alpha))),
        );
        body = body.child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .mt(px(12.))
                .child(
                    text("无壁纸时面板恢复纯色。")
                        .flex_1()
                        .text_size(px(11.))
                        .line_height(relative(1.6))
                        .text_color(p.text_tertiary),
                )
                .when(has, |d| {
                    d.child(Button::new("wp-clear", "清除壁纸").small().on_click(cb0(cx, |this, _, cx| this.wp_clear(cx))))
                }),
        );
        body.into_any_element()
    }

    // ===== 动画 =====

    /// 整份回传：外壳落盘并写进全局
    fn push_motion(&mut self, cx: &mut Context<Self>) {
        cx.emit(AppearanceEvent::Motion(self.motion.clone()));
        cx.notify();
    }

    fn motion_switch(&self, id: &'static str, checked: bool, disabled: bool, cx: &mut Context<Self>, f: fn(&mut MotionPrefs)) -> Stateful<Div> {
        switch(
            &cx.palette(),
            id,
            checked,
            false,
            disabled,
            cb0(cx, move |this, _, cx| {
                f(&mut this.motion);
                this.push_motion(cx);
            }),
        )
    }

    /// 设置 · 外观 · 动画（对齐 AnimationForm.vue）
    fn animation_tab(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = cx.palette();
        let m = self.motion.clone();
        let on = m.enabled;
        let speed_ix = match m.speed.as_str() {
            "fast" => 0,
            "slow" => 2,
            _ => 1,
        };
        let offset_ix = match m.offset.as_str() {
            "none" => 0,
            "light" => 1,
            _ => 2,
        };
        let pick = |cx: &mut Context<Self>, key: &'static str, options: [&'static str; 3]| {
            cb(cx, move |this: &mut Self, ix: usize, _, cx| {
                let value = options[ix.min(2)];
                if key == "speed" {
                    this.motion.speed = value.into();
                } else {
                    this.motion.offset = value.into();
                }
                this.push_motion(cx);
            })
        };

        div()
            .flex()
            .flex_col()
            
            .child(divider(&p, "基本"))
            .child(motion_row(
                &p,
                "启用动画",
                "总开关。关闭后所有过渡与入场动画瞬时完成。",
                self.motion_switch("motion-enabled", on, false, cx, |m| m.enabled = !m.enabled),
            ))
            .child(motion_row(
                &p,
                "回弹效果",
                "入场带轻微弹性回弹；关闭则平滑收尾（无 overshoot）。",
                self.motion_switch("motion-bounce", m.bounce, !on, cx, |m| m.bounce = !m.bounce),
            ))
            .child(divider(&p, "节奏"))
            .child(motion_row(
                &p,
                "动画速度",
                "整体快慢。觉得「弹太久」可调快。",
                segmented(&p, "motion-speed", &["快", "正常", "慢"], speed_ix, !on, pick(cx, "speed", ["fast", "normal", "slow"])),
            ))
            .child(motion_row(
                &p,
                "入场位移",
                "元素入场时的上移距离。「无」即纯淡入。",
                segmented(&p, "motion-offset", &["无", "轻微", "明显"], offset_ix, !on, pick(cx, "offset", ["none", "light", "strong"])),
            ))
            .child(divider(&p, "细节"))
            .child(motion_row(
                &p,
                "卡片错峰入场",
                "仪表盘统计卡依次浮现；关闭则同时出现。",
                self.motion_switch("motion-stagger", m.stagger, !on, cx, |m| m.stagger = !m.stagger),
            ))
            .child(motion_row(
                &p,
                "数字滚动",
                "仪表盘统计数字从 0 滚到真值；关闭则直接显示终值。",
                self.motion_switch("motion-count", m.count_up, !on, cx, |m| m.count_up = !m.count_up),
            ))
            .child(
                text("系统开启了「减少动态效果」时，动画会自动降级为瞬时，优先于以上设置。")
                    .mt(px(16.))
                    .text_size(px(11.))
                    .line_height(relative(1.6))
                    .text_color(p.text_disabled),
            )
            .into_any_element()
    }

    /// 数据目录没打开时的壁纸页：保留标题，说明原因
    fn placeholder(&self, cx: &App, title: &'static str, icon_name: IconName, lines: &[&'static str]) -> AnyElement {
        let p = cx.palette();
        let mut body = div().flex().flex_col().child(divider(&p, title));
        let mut card = div().flex().flex_col().items_center().py(px(40.)).gap(px(6.)).border_1().border_dashed().border_color(p.border_light).rounded(px(RAD_LG)).child(icon(icon_name, 28.).text_color(p.text_disabled).mb(px(6.)));
        for (i, line) in lines.iter().enumerate() {
            card = card.child(
                text(*line)
                    .text_size(px(if i == 0 { 13. } else { 12. }))
                    .line_height(relative(1.6))
                    .text_color(if i == 0 { p.text_secondary } else { p.text_tertiary }),
            );
        }
        body = body.child(card);
        body.into_any_element()
    }
}

impl Render for AppearanceSection {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.palette();
        let sub = self.sub;
        let body = match sub {
            Sub::Theme => self.theme_tab(cx),
            Sub::Wallpaper => self.wallpaper_tab(cx),
            Sub::Animation => self.animation_tab(cx),
        };
        div().w_full().flex().flex_col().child(
            div()
                .flex()
                .gap(px(4.))
                .mb(px(16.))
                .border_b_1()
                .border_color(p.border_light)
                .child(underline_tabs(&p, "appearance-sub", &["主题", "壁纸", "动画"], sub as usize, cb(cx, |this, ix: usize, _, cx| this.on_sub(ix, cx)))),
        ).child(body)
    }
}

/// 节分隔（a-divider orientation=left plain）：带文字的分割线上下 16px；文字两侧各留 1em，
/// 左侧是 5% 宽的短线、右侧通到底；plain = 14px 常规字重、标题色
fn divider(p: &Palette, label: &'static str) -> Div {
    let line = || div().h(px(1.)).bg(p.border_light);
    div()
        .flex()
        .items_center()
        .my(px(16.))
        .child(line().w(relative(0.05)))
        .child(div().flex_none().w(px(14.)))
        .child(text(label).text_size(px(14.)).line_height(relative(1.5714)).text_color(p.text_primary))
        .child(div().flex_none().w(px(14.)))
        .child(line().flex_1())
}

/// 主题预览卡片（ThemePreviewCard.vue：140×90、8px 圆角、10px 内边距、4px 主色竖条、
/// 标题 + 三条 4px 线 + 语义色圆点；选中时主色描边 + 右下角对勾）。预览一律用深色变体
fn preview_card(
    p: &Palette,
    id: impl Into<ElementId>,
    label: &'static str,
    c: &ThemeColors,
    active: bool,
    on_click: Rc<dyn Fn(&mut Window, &mut App)>,
) -> Stateful<Div> {
    let pc = |s: &str, fallback: Hsla| tc::parse_color(s).unwrap_or(fallback);
    let (primary, border, surface) = (pc(&c.primary, p.primary), pc(&c.border_base, p.border_base), pc(&c.bg_surface, p.bg_surface));
    let line = |w: f32, color: Hsla| div().h(px(4.)).rounded(px(2.)).w(relative(w)).bg(color);
    let mut body = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap(px(4.))
        .child(text(label).text_size(px(12.)).line_height(relative(1.)).font_weight(FontWeight::SEMIBOLD).text_color(pc(&c.text_primary, p.text_primary)))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.))
                .mt(px(2.))
                .child(line(0.7, pc(&c.text_tertiary, p.text_tertiary)))
                .child(line(0.5, pc(&c.text_disabled, p.text_disabled)))
                .child(line(0.6, pc(&c.primary_bg, p.primary_bg))),
        );
    let mut dot_row = div().flex().gap(px(4.)).mt_auto();
    for color in [&c.success, &c.warning, &c.danger, &c.info] {
        dot_row = dot_row.child(div().size(px(8.)).rounded_full().bg(pc(color, p.text_tertiary)));
    }
    body = body.child(dot_row);

    div()
        .id(id)
        .relative()
        .flex()
        .flex_none()
        .gap(px(8.))
        .p(px(10.))
        .w(px(140.))
        .h(px(90.))
        .rounded(px(RAD_LG))
        .border_1()
        .border_color(if active { primary } else { border })
        .bg(surface)
        .when(active, |d| {
            d.shadow(vec![BoxShadow::new(px(0.), px(0.), hsla(0., 0., 1., 0.1)).spread_radius(px(2.))])
        })
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            on_click(window, cx);
        })
        .child(div().flex_none().w(px(4.)).rounded(px(2.)).bg(primary))
        .child(body)
        .when(active, |d| d.child(icon(IconName::Check, 14.).absolute().right(px(6.)).bottom(px(4.)).text_color(primary)))
}

/// 说明条里的片段：普通 / 加粗（`<b>`）/ 行内代码（`<code>`）/ 一个词间距。
/// 句子按标点切成短片段，片段之间才能换行（GPUI 没有行内富文本流）
enum Frag {
    T(&'static str),
    B(&'static str),
    C(&'static str),
    S,
}

/// `<li>`：默认实心圆点在左（原版没去掉浏览器的 list-style: disc），文字到边自动换行
fn tip_li(p: &Palette, parts: Vec<AnyElement>) -> Div {
    div()
        .flex()
        .items_start()
        .child(
            div()
                .flex_none()
                .relative()
                .w(px(18.))
                .self_stretch()
                .child(div().absolute().left(px(9.)).top(px(7.)).size(px(4.)).rounded_full().bg(p.text_secondary)),
        )
        .child(div().flex_1().min_w_0().flex().flex_wrap().items_center().children(parts))
}

fn frags(p: &Palette, parts: &[Frag]) -> Vec<AnyElement> {
    parts
        .iter()
        .map(|f| match f {
            Frag::T(s) => text(*s).min_w_0().into_any_element(),
            Frag::B(s) => text(*s).min_w_0().font_weight(FontWeight::BOLD).into_any_element(),
            Frag::S => div().flex_none().w(px(4.)).into_any_element(),
            Frag::C(s) => div()
                .flex_none()
                .px(px(4.))
                .rounded(px(3.))
                .bg(p.bg_input)
                .font_family(MONO)
                .text_size(px(11.))
                .child(*s)
                .into_any_element(),
        })
        .collect()
}

/// antd `a-alert type="info" show-icon` 带说明的样式：info-bg 底、8px 圆角、15/16 内边距；
/// 左侧 24px info 色图标，标题 16px 标题色、下边距 4
fn info_alert(p: &Palette, title: &'static str, icon_name: IconName, description: Div) -> Div {
    div()
        .flex()
        .items_start()
        .px(px(16.))
        .py(px(15.))
        .rounded(px(RAD_LG))
        .bg(p.info_bg)
        .child(div().flex_none().mr(px(16.)).child(icon(icon_name, 24.).text_color(p.info)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(text(title).text_size(px(16.)).line_height(relative(1.5714)).text_color(p.text_primary).mb(px(4.)))
                .child(description),
        )
}

/// 「壁纸说明」的五条（WallpaperSection.vue）。原生端两处按实际情况改了措辞：
/// 不支持 AVIF；面板没有毛玻璃（壁纸自身按「模糊度」模糊，面板只是半透明）
fn wallpaper_tips(p: &Palette) -> Div {
    let li = |parts: &[Frag]| tip_li(p, frags(p, parts));
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .text_size(px(12.))
        .line_height(relative(1.5714))
        .text_color(p.text_secondary)
        .child(li(&[Frag::T("推荐比例"), Frag::S, Frag::B("16:9"), Frag::T("（横屏，匹配宽屏窗口）；分辨率"), Frag::S, Frag::B("1920×1080"), Frag::S, Frag::T("或更高更清晰。")]))
        .child(li(&[Frag::T("支持格式：PNG / JPG / WebP / GIF / BMP（原生版暂不支持"), Frag::S, Frag::T("AVIF）。")]))
        .child(li(&[
            Frag::T("壁纸作为主窗口背景，顶栏 / 侧栏 / 底栏 / 卡片按「面板透明度」各自半透明；"),
            Frag::T("调高「遮罩」可保证文字可读。"),
        ]))
        .child(li(&[Frag::T("图片存于数据目录"), Frag::S, Frag::C("wallpapers/"), Frag::T("，随备份保存。")]))
        .child(li(&[Frag::T("启用壁纸后如觉文字对比不足，可调高「遮罩」或换一套配色预设。")]))
}

/// .wp-row：84px 标签 + 撑满的滑块（antd Slider 左右各留 6px）+ 44px 右对齐的等宽数值
fn wp_slider_row(p: &Palette, label: &'static str, state: &Entity<SliderState>, id: &'static str, val: String, disabled: bool) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(12.))
        .child(text(label).flex_none().w(px(84.)).text_size(px(13.)).text_color(p.text_secondary))
        .child(div().flex_1().min_w_0().flex().items_center().mx(px(6.)).child(slider_fill(state, id).disabled(disabled)))
        .child(
            text(val)
                .flex_none()
                .w(px(44.))
                .text_right()
                .font_family(MONO)
                .text_size(px(12.))
                .text_color(p.text_tertiary),
        )
}

/// .anim-row：左说明 + 右控件，上下 14px 内边距、底部细线；标题 13/600 主文字色，说明 12px 弱化色
fn motion_row(p: &Palette, title: &'static str, desc: &'static str, control: impl IntoElement) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.))
        .py(px(14.))
        .border_b_1()
        .border_color(p.border_light)
        .child(
            div()
                .flex()
                .flex_col()
                .min_w_0()
                .child(text(title).text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).text_color(p.text_primary))
                .child(text(desc).mt(px(3.)).text_size(px(12.)).line_height(relative(1.6)).text_color(p.text_tertiary)),
        )
        .child(control)
}
