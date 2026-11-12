//! appearance —— 设置 · 外观：主题（预设 / 自定义色板 / 导入导出）、壁纸、动画。
//!
//! 对齐 views/settings/components/AppearanceForm.vue + ThemePreviewCard.vue：
//! - 预览卡片永远用预设的深色变体渲染（原版同理，自定义卡片用 custom.dark）；
//! - 自定义色板深 / 浅各一份，切「深色 / 浅色」页签即切应用的明暗——改哪套就看哪套；
//! - 改动即时生效：每次改动整份回传给外壳（`SettingsEvent::Theme`），外壳落盘并重刷窗口；
//! - 导入 / 导出与原版 `byte-pass-theme.json` 同构（区域覆盖原样保留，原生版暂不消费）。
//!
//! 壁纸页对齐 WallpaperSection.vue：文件与成品图在全局的 [`Wallpaper`] 实体里（上传 / 选中 / 删除 /
//! 三个滑块都改它），它发 `SettingsEvent::Wallpaper` 给外壳落盘；动画页对齐 AnimationForm.vue，
//! 偏好在本视图里编辑，改动整份回传（`SettingsEvent::Motion`）。

use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::Sizable;
use gpui_kit::component::color_picker::{ColorPicker, ColorPickerEvent, ColorPickerState};
use gpui_kit::component::input::{Input, InputEvent, InputState, TextareaState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::screens::settings_common::pane_title;

/// 外观分区对外事件（设置页转发给外壳落盘 / 重刷）
pub enum AppearanceEvent {
    /// 主题改动：预设 + 深浅两份自定义色板（整份回传）；mode = 顺带切换明暗
    Theme(ThemeSelection),
    /// 动画偏好改动（壁纸改动走全局 Wallpaper 实体的事件）
    Motion(crate::prefs::MotionPrefs),
}
use crate::prefs::MotionPrefs;
use crate::style::*;
use crate::theme_colors::{self as tc, TOKEN_GROUPS, ThemeColors, ThemePair, ThemeState};
use crate::wallpaper::Wallpaper;
use crate::widgets::form::{segmented, switch, underline_tabs};
use crate::widgets::*;

/// 主题改动：预设 + 深浅两份自定义色板（整份回传）；`mode` = 顺带切换明暗
#[derive(Clone)]
pub struct ThemeSelection {
    pub preset: String,
    pub custom_light: ThemeColors,
    pub custom_dark: ThemeColors,
    pub mode: Option<String>,
    pub regions: crate::theme_colors::RegionSet,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sub {
    Theme,
    Wallpaper,
    Animation,
}

/// 一个可编辑 token 的取色器 + 十六进制输入
struct Picker {
    color: Entity<ColorPickerState>,
    hex: Entity<InputState>,
}

pub struct AppearanceSection {
    sub: Sub,
    preset: String,
    light: ThemeColors,
    dark: ThemeColors,
    /// 正在编辑（也正在预览）的变体是否为深色
    edit_dark: bool,
    /// 明暗跟随系统（三态：跟随系统 / 浅色 / 深色）
    follow_system: bool,
    /// 自定义编辑器：可视化 / JSON 代码
    json_mode: bool,
    /// 区域覆盖（header/sider/footer/content/card × bg/text/textSub，深浅两套）
    regions: crate::theme_colors::RegionSet,
    /// 区域覆盖的 15 个十六进制输入（顺序：5 区 × bg/text/textSub，随变体同步）
    region_inputs: Vec<Entity<InputState>>,
    /// 十六进制输入框获得焦点的 token 下标（描边高亮）
    focused_hex: Option<usize>,
    json: Entity<TextareaState>,
    f_json: Entity<TextareaInput>,
    /// 顺序同 TOKEN_GROUPS
    pickers: Vec<Picker>,
    /// 程序回填取色器 / 输入框期间忽略它们发的事件
    syncing: bool,
    /// 文件对话框任务（Task 丢弃即取消，必须留住）
    task: Option<Task<()>>,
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

/// 可编辑 token 的 key 列表（顺序同 TOKEN_GROUPS）
fn field_keys() -> Vec<&'static str> {
    TOKEN_GROUPS.iter().flat_map(|g| g.fields.iter().map(|f| f.key)).collect()
}

/// 另存 / 打开对话框的起始目录：用户目录下的「文档」，没有就用用户目录
fn default_dir() -> PathBuf {
    if let Ok(home) = std::env::var("USERPROFILE") {
        let docs = PathBuf::from(&home).join("Documents");
        return if docs.is_dir() { docs } else { PathBuf::from(home) };
    }
    std::env::current_dir().unwrap_or_default()
}

/// 没写扩展名时补上
fn with_ext(mut path: PathBuf, ext: &str) -> PathBuf {
    if path.extension().and_then(|e| e.to_str()).is_none_or(|e| !e.eq_ignore_ascii_case(ext)) {
        let mut name = path.file_name().map(|s| s.to_os_string()).unwrap_or_default();
        name.push(format!(".{ext}"));
        path.set_file_name(name);
    }
    path
}

impl AppearanceSection {
    pub fn new(theme: ThemeSelection, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (preset, light, dark) = (theme.preset, theme.custom_light, theme.custom_dark);
        let theme_regions = theme.regions;
        let follow_system = theme.mode.as_deref() == Some("auto");
        let edit_dark = theme.mode.as_deref() != Some("light");

        let mut pickers = Vec::new();
        let mut subs = Vec::new();
        for (ix, key) in field_keys().into_iter().enumerate() {
            let raw = if edit_dark { &dark } else { &light }.get(key).unwrap_or("").to_string();
            let initial = tc::parse_color(&raw).unwrap_or(hsla(0., 0., 0., 1.));
            let color = cx.new(|cx| ColorPickerState::new(window, cx).default_value(initial));
            let hex = cx.new(|cx| InputState::new(window, cx).default_value(raw));
            subs.push(cx.subscribe_in(&hex, window, move |this, _, ev: &InputEvent, window, cx| this.on_hex_event(ix, ev, window, cx)));
            subs.push(cx.subscribe_in(&color, window, move |this, _, ev: &ColorPickerEvent, window, cx| this.on_color_event(ix, ev, window, cx)));
            pickers.push(Picker { color, hex });
        }
        // 区域覆盖输入（5 区 × bg/text/textSub）
        let mut region_inputs = Vec::new();
        for ix in 0..15 {
            let inp = cx.new(|cx| InputState::new(window, cx).placeholder("#RRGGBB"));
            subs.push(cx.subscribe_in(&inp, window, move |this, _, ev: &InputEvent, window, cx| {
                this.on_region_hex(ix, ev, window, cx)
            }));
            region_inputs.push(inp);
        }
        let json = cx.new(|cx| TextareaState::new(window, cx).placeholder("主题 JSON").rows(14));
        let f_json = cx.new(|cx| TextareaInput::new(json.clone(), window, cx));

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
            light,
            dark,
            edit_dark,
            follow_system,
            json_mode: false,
            regions: theme_regions,
            region_inputs,
            focused_hex: None,
            json,
            f_json,
            pickers,
            syncing: false,
            task: None,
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

    fn edited(&self) -> &ThemeColors {
        if self.edit_dark { &self.dark } else { &self.light }
    }

    fn edited_mut(&mut self) -> &mut ThemeColors {
        if self.edit_dark { &mut self.dark } else { &mut self.light }
    }

    fn edited_mode(&self) -> &'static str {
        if self.edit_dark { "dark" } else { "light" }
    }

    /// 跟随系统时不动应用明暗（None = 不切模式）
    fn push_mode(&self) -> Option<&'static str> {
        if self.follow_system {
            None
        } else {
            Some(self.edited_mode())
        }
    }

    /// 明暗三态：0 跟随系统 / 1 浅色 / 2 深色（选显式项顺带切编辑变体）
    fn on_mode_pick(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        match ix {
            0 => {
                self.follow_system = true;
                self.push(Some("auto"), cx);
            }
            1 => {
                self.follow_system = false;
                if self.edit_dark {
                    self.edit_dark = false;
                    self.sync_pickers(window, cx);
                }
                self.push(Some("light"), cx);
            }
            _ => {
                self.follow_system = false;
                if !self.edit_dark {
                    self.edit_dark = true;
                    self.sync_pickers(window, cx);
                }
                self.push(Some("dark"), cx);
            }
        }
    }

    /// 整份回传：外壳落盘并按当前预设 + 明暗重刷
    fn push(&mut self, mode: Option<&str>, cx: &mut Context<Self>) {
        cx.emit(AppearanceEvent::Theme(ThemeSelection {
            preset: self.preset.clone(),
            custom_light: self.light.clone(),
            custom_dark: self.dark.clone(),
            mode: mode.map(str::to_string),
            regions: self.regions.clone(),
        }));
        cx.notify();
    }

    /// 把编辑中的色板回填到所有取色器 / 输入框（切变体、重置、自动协调、导入之后）
    fn sync_pickers(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let edited = self.edited().clone();
        self.syncing = true;
        for (ix, key) in field_keys().into_iter().enumerate() {
            let raw = edited.get(key).unwrap_or("").to_string();
            let picker = &self.pickers[ix];
            if let Some(c) = tc::parse_color(&raw) {
                picker.color.update(cx, |s, cx| s.set_value(c, window, cx));
            }
            if picker.hex.read(cx).value().as_ref() != raw.as_str() {
                picker.hex.update(cx, |s, cx| s.set_value(raw, window, cx));
            }
        }
        self.syncing = false;
    }

    fn current_state(&self) -> ThemeState {
        ThemeState {
            preset: self.preset.clone(),
            mode: self.edited_mode().into(),
            custom: ThemePair { light: self.light.clone(), dark: self.dark.clone() },
            regions: Some(self.regions.clone()),
            ..ThemeState::default()
        }
    }

    /// 应用一份主题（文件导入 / JSON 应用）：预设 + 两份自定义色板 + 区域覆盖；明暗只在文件写明时才切
    fn apply_state(&mut self, s: ThemeState, window: &mut Window, cx: &mut Context<Self>) {
        let mode = match s.mode.as_str() {
            "light" | "dark" => {
                self.edit_dark = s.mode == "dark";
                Some(s.mode.clone())
            }
            _ => None,
        };
        self.preset = s.preset;
        self.light = s.custom.light;
        self.dark = s.custom.dark;
        self.regions = s.regions.unwrap_or_default();
        self.sync_region_inputs(window, cx);
        self.sync_pickers(window, cx);
        self.push(mode.as_deref(), cx);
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
        self.push(None, cx);
    }

    fn on_editor_mode(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.json_mode = ix == 1;
        if self.json_mode {
            self.refresh_json(window, cx);
        }
        cx.notify();
    }

    /// 切深 / 浅：顺带切应用明暗（改哪套就看哪套）
    fn on_variant(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let dark = ix == 0;
        if dark != self.edit_dark {
            self.edit_dark = dark;
            self.sync_pickers(window, cx);
            self.sync_region_inputs(window, cx);
            self.push(self.push_mode(), cx);
        }
    }

    fn on_color_event(&mut self, ix: usize, ev: &ColorPickerEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.syncing {
            return;
        }
        let ColorPickerEvent::Change(Some(color)) = ev else { return };
        let key = field_keys()[ix];
        let dark = self.edit_dark;
        tc::set_token(self.edited_mut(), dark, key, &tc::to_hex(*color));
        // 改主色会连带改派生项（淡底 / 描边 / 悬停 / 按下），一并回填
        self.sync_pickers(window, cx);
        self.push(None, cx);
    }

    /// 当前变体的区域 map（可变）
    fn regions_mut(&mut self) -> &mut crate::theme_colors::RegionMap {
        if self.edit_dark {
            &mut self.regions.dark
        } else {
            &mut self.regions.light
        }
    }

    /// 回填区域输入（切变体 / 导入后）
    fn sync_region_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let map = if self.edit_dark { self.regions.dark.clone() } else { self.regions.light.clone() };
        self.syncing = true;
        for (ix, (key, _)) in crate::theme_colors::REGION_KEYS.iter().enumerate() {
            let o = map.get(*key).cloned().unwrap_or_default();
            for (j, val) in [o.bg, o.text, o.text_sub].into_iter().enumerate() {
                self.region_inputs[ix * 3 + j].update(cx, |s, cx| s.set_value(val, window, cx));
            }
        }
        self.syncing = false;
    }

    /// 区域十六进制输入：改动即应用（空 = 清除覆盖）
    fn on_region_hex(&mut self, ix: usize, ev: &InputEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.syncing {
            return;
        }
        if !matches!(ev, InputEvent::Change) {
            return;
        }
        let raw = self.region_inputs[ix].read(cx).value().trim().to_string();
        if !raw.is_empty() && tc::parse_color(&raw).is_none() {
            self.sync_region_inputs(window, cx); // 非法值回退
            return;
        }
        let (key, attr) = (crate::theme_colors::REGION_KEYS[ix / 3].0, ix % 3);
        let entry = self.regions_mut().entry(key.to_string()).or_default();
        match attr {
            0 => entry.bg = raw,
            1 => entry.text = raw,
            _ => entry.text_sub = raw,
        }
        self.push(None, cx);
    }

    /// 区域覆盖编辑器（当前变体；跨预设保留）
    fn region_editor(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = cx.palette();
        let mut rows = div().flex().flex_col().gap_2();
        for (ix, (key, label)) in crate::theme_colors::REGION_KEYS.iter().enumerate() {
            let _ = key;
            let mut row = div().flex().items_center().gap_2().child(
                text(*label).w(px(88.)).text_size(px(12.)).text_color(p.text_secondary),
            );
            for j in 0..3 {
                let name = ["背景", "文字", "次要文字"][j];
                row = row.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(text(name).text_size(px(10.)).text_color(p.text_tertiary))
                        .child(crate::widgets::small_input(
                            &p,
                            format!("reg-{ix}-{j}"),
                            &self.region_inputs[ix * 3 + j],
                            96.,
                            false,
                        )),
                );
            }
            rows = rows.child(row);
        }
        div()
            .mt(px(16.))
            .flex()
            .flex_col()
            .child(divider(&p, "区域覆盖"))
            .child(
                text("顶部栏 / 侧边栏 / 底部栏 / 内容区 / 卡片的独立配色，跨预设保留；留空跟随主题。")
                    .text_size(px(11.))
                    .text_color(p.text_tertiary),
            )
            .child(rows)
            .into_any_element()
    }

    fn on_hex_event(&mut self, ix: usize, ev: &InputEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.syncing {
            return;
        }
        match ev {
            InputEvent::Focus => {
                self.focused_hex = Some(ix);
                cx.notify();
            }
            InputEvent::Blur | InputEvent::PressEnter { .. } => {
                // 回车是明确提交：非法值提示；失焦（输入到一半点走、或清空后多按了退格）只静默退回
                let explicit = matches!(ev, InputEvent::PressEnter { .. });
                if !explicit {
                    self.focused_hex = None;
                }
                let key = field_keys()[ix];
                let raw = self.pickers[ix].hex.read(cx).value().trim().to_string();
                if tc::parse_color(&raw).is_none() {
                    // 非法输入：退回当前值
                    let cur = self.edited().get(key).unwrap_or("").to_string();
                    self.pickers[ix].hex.update(cx, |s, cx| s.set_value(cur, window, cx));
                    if explicit {
                        toast(window, cx, Toast::Warning, format!("「{raw}」不是有效的颜色值"));
                    }
                    cx.notify();
                    return;
                }
                let dark = self.edit_dark;
                tc::set_token(self.edited_mut(), dark, key, &raw);
                self.sync_pickers(window, cx);
                self.push(None, cx);
            }
            _ => {}
        }
    }

    /// 基于当前编辑变体的页面底色自动派生协调色板（保留主色 + 状态色）
    fn on_auto_fit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let next = self.edited().auto_fitted(self.edit_dark);
        *self.edited_mut() = next;
        self.sync_pickers(window, cx);
        self.push(None, cx);
        toast(window, cx, Toast::Success, "已按底色自动协调");
    }

    /// 重置：两份变体都回到默认配色（对齐 AppearanceForm.resetVariant → 经典蓝）
    fn on_reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dark = ThemeColors::preset("blue", true);
        self.light = ThemeColors::preset("blue", false);
        self.sync_pickers(window, cx);
        self.push(None, cx);
        toast(window, cx, Toast::Success, "已重置为默认配色");
    }

    fn refresh_json(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.current_state().to_json();
        self.json.update(cx, |s, cx| s.set_value(text, window, cx));
    }

    fn on_apply_json(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.json.read(cx).value().to_string();
        match ThemeState::parse(&text) {
            Ok(s) => {
                self.apply_state(s, window, cx);
                toast(window, cx, Toast::Success, "已应用 JSON 主题");
            }
            Err(e) => toast(window, cx, Toast::Error, e),
        }
    }

    // ===== 导入 / 导出 =====

    fn export(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let state = self.current_state();
        let rx = cx.prompt_for_new_path(&default_dir(), Some("byte-pass-theme.json"));
        let win = window.window_handle();
        self.task = Some(cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(path))) = rx.await else { return };
            let path = with_ext(path, "json");
            let done = std::fs::write(&path, state.to_json()).map_err(|e| e.to_string());
            let _ = win.update(cx, |_root, window, cx| {
                this.update(cx, |_this, cx| {
                    match &done {
                        Ok(()) => toast(window, cx, Toast::Success, format!("已导出：{}", path.display())),
                        Err(e) => toast(window, cx, Toast::Error, format!("导出失败：{e}")),
                    }
                })
                .ok();
            });
        }));
    }

    fn import(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("选择要导入的主题（.json）".into()),
        });
        let win = window.window_handle();
        self.task = Some(cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else { return };
            let Some(file) = paths.into_iter().next() else { return };
            let loaded = std::fs::read_to_string(&file).map_err(|e| e.to_string()).and_then(|text| ThemeState::parse(&text));
            let _ = win.update(cx, |_root, window, cx| {
                this.update(cx, |this, cx| match loaded {
                    Ok(s) => {
                        this.apply_state(s, window, cx);
                        toast(window, cx, Toast::Success, "主题已导入");
                    }
                    Err(e) => toast(window, cx, Toast::Error, e),
                })
                .ok();
            });
        }));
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
                4,
                preset == def.key,
                cb0(cx, move |this, _, cx| this.on_preset(def.key, cx)),
            ));
        }
        grid = grid.child(preview_card(
            &p,
            "theme-card-custom",
            "自定义",
            &self.dark,
            3,
            preset == tc::CUSTOM,
            cb0(cx, |this, _, cx| this.on_preset(tc::CUSTOM, cx)),
        ));

        let mode_ix = if self.follow_system { 0 } else if self.edit_dark { 2 } else { 1 };
        let mode_row = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .mt(px(8.))
            .child(text("明暗").text_size(px(13.)).text_color(p.text_secondary))
            .child(segmented(
                &p,
                "ap-mode",
                &["跟随系统", "浅色", "深色"],
                mode_ix,
                false,
                cb(cx, |this, ix: usize, window, cx| this.on_mode_pick(ix, window, cx)),
            ));
        let mut body = div()
            .flex()
            .flex_col()
            .pt(px(8.))
            .px(px(4.))
            .child(mode_row)
            .child(divider(&p, "配色方案"))
            .child(grid);
        if preset == tc::CUSTOM {
            body = body.child(self.custom_editor(cx));
        }
        body = body.child(self.region_editor(cx));
        body.into_any_element()
    }

    fn custom_editor(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = cx.palette();
        let json_mode = self.json_mode;
        let mut editor = div()
            .mt(px(16.))
            .p(px(16.))
            .flex()
            .flex_col()
            .bg(p.bg_elevated)
            .border_1()
            .border_color(p.border_light)
            .rounded(px(RAD_LG))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .mb(px(16.))
                    .child(text("自定义主题配色").text_size(px(14.)).line_height(relative(1.5)).font_weight(FontWeight::SEMIBOLD).text_color(p.text_primary))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .ml_auto()
                            .child(Button::new("theme-export", "导出").icon(IconName::Download).small().on_click(cb0(cx, |this, window, cx| this.export(window, cx))))
                            .child(Button::new("theme-import", "导入").icon(IconName::Upload).small().on_click(cb0(cx, |this, window, cx| this.import(window, cx))))
                            .child(pill_tabs(&p, "theme-editor-mode", &["可视化", "JSON 代码"], usize::from(json_mode), cb(cx, |this, ix: usize, window, cx| this.on_editor_mode(ix, window, cx)))),
                    ),
            );
        if json_mode {
            editor = editor.child(self.json_editor(cx));
        } else {
            editor = editor.child(self.visual_editor(cx));
        }
        editor.into_any_element()
    }

    fn visual_editor(&self, cx: &mut Context<Self>) -> Div {
        let p = cx.palette();
        let edit_dark = self.edit_dark;
        let subhead = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .mb(px(16.))
            .child(pill_tabs(&p, "theme-variant", &["深色", "浅色"], usize::from(!edit_dark), cb(cx, |this, ix: usize, window, cx| this.on_variant(ix, window, cx))))
            .child(text("改动即时生效").text_size(px(11.)).text_color(p.text_tertiary))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .ml_auto()
                    .child(Button::new("theme-autofit", "按底色自动协调").small().on_click(cb0(cx, |this, window, cx| this.on_auto_fit(window, cx))))
                    .child(Button::new("theme-reset", "重置").small().on_click(cb0(cx, |this, window, cx| this.on_reset(window, cx)))),
            );

        let focused_hex = self.focused_hex;
        let mut groups = div().flex().flex_col().gap(px(20.));
        let mut ix = 0;
        for group in TOKEN_GROUPS.iter() {
            let mut rows = div().flex().flex_col().gap(px(8.));
            for field in group.fields.iter() {
                let picker = &self.pickers[ix];
                rows = rows.child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(ColorPicker::new(&picker.color).large())
                        .child(text(field.label).flex_1().text_size(px(13.)).line_height(relative(1.5)).text_color(p.text_secondary))
                        .child(hex_input(&p, SharedString::from(format!("theme-hex-{ix}")), &picker.hex, focused_hex == Some(ix))),
                );
                ix += 1;
            }
            groups = groups.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(text(group.label).text_size(px(11.)).line_height(relative(1.5)).font_weight(FontWeight::SEMIBOLD).text_color(p.text_tertiary))
                    .child(rows),
            );
        }

        div().flex().flex_col().child(subhead).child(groups)
    }

    fn json_editor(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            // 多行框自带描边和底色（输入框外观），这里只定高度和等宽字号
            .child(div().h(px(360.)).font_family(MONO).text_size(px(13.)).child(self.f_json.clone()))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(8.))
                    .child(Button::new("theme-json-refresh", "刷新").small().on_click(cb0(cx, |this, window, cx| this.refresh_json(window, cx))))
                    .child(Button::new("theme-json-apply", "应用").primary().small().on_click(cb0(cx, |this, window, cx| this.on_apply_json(window, cx)))),
            )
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

        let mut body = div().flex().flex_col().pt(px(8.)).px(px(4.)).child(divider(&p, "壁纸"));
        body = body.child(
            div()
                .flex()
                .items_center()
                .gap(px(8.))
                .mb(px(12.))
                .child(switch(&p, "wp-enable", prefs.enabled, true, !has, cb0(cx, |this, _, cx| this.wp_toggle(cx))))
                .child(text("启用壁纸").text_size(px(13.)).font_weight(FontWeight::SEMIBOLD).text_color(p.text_secondary))
                .child(
                    text("关闭后恢复纯色面板，已上传壁纸保留。")
                        .flex_1()
                        .text_size(px(11.))
                        .line_height(relative(1.6))
                        .text_color(p.text_tertiary),
                ),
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
            .pt(px(8.))
            .px(px(4.))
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
        let mut body = div().flex().flex_col().pt(px(8.)).px(px(4.)).child(divider(&p, title));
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
        div().flex().flex_col().child(pane_title(&p, "外观")).child(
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

/// 十六进制输入（.color-hex：110×26、3px 6px 内边距、弱边框、3px 圆角、等宽 12px；
/// 聚焦时描边转主色）
fn hex_input(p: &Palette, id: SharedString, state: &Entity<InputState>, focused: bool) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .w(px(110.))
        .h(px(26.))
        .px(px(6.))
        .rounded(px(RAD_XS))
        .border_1()
        .border_color(if focused { p.primary } else { p.border_light })
        .bg(p.bg_input)
        .font_family(MONO)
        .text_size(px(12.))
        .text_color(p.text_secondary)
        // 输入框自己处理鼠标，不冒泡到窗口拖动区
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(div().flex_1().min_w_0().child(Input::new(state).appearance(false)))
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

/// 并排的小页签（.mode-tab / .editor-tab：4px 12px 内边距、1px 主边框、4px 圆角、12px；
/// 选中 = 主色实底 + 反色文字，未选 = 弱化色）
fn pill_tabs(p: &Palette, id_prefix: &'static str, tabs: &[&'static str], active: usize, on_pick: Rc<dyn Fn(usize, &mut Window, &mut App)>) -> Div {
    let mut row = div().flex().items_center().gap(px(2.));
    for (i, label) in tabs.iter().enumerate() {
        let on = i == active;
        let on_pick = on_pick.clone();
        let (hbg, hfg) = (p.bg_input, p.text_primary);
        row = row.child(
            div()
                .id(SharedString::from(format!("{id_prefix}-{i}")))
                .flex()
                .flex_none()
                .items_center()
                .px(px(12.))
                .py(px(4.))
                .rounded(px(RAD_SM))
                .border_1()
                .border_color(if on { p.primary } else { p.border_base })
                .bg(if on { p.primary } else { hsla(0., 0., 0., 0.) })
                .text_size(px(12.))
                .line_height(relative(1.5))
                .text_color(if on { p.on_primary } else { p.text_tertiary })
                .cursor_pointer()
                .when(!on, |d| d.hover(move |s| s.bg(hbg).text_color(hfg)))
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    cx.stop_propagation();
                    on_pick(i, window, cx);
                })
                .child(*label),
        );
    }
    row
}

/// 主题预览卡片（ThemePreviewCard.vue：140×90、8px 圆角、10px 内边距、4px 主色竖条、
/// 标题 + 三条 4px 线 + 语义色圆点；选中时主色描边 + 右下角对勾）。预览一律用深色变体
#[allow(clippy::too_many_arguments)]
fn preview_card(
    p: &Palette,
    id: impl Into<ElementId>,
    label: &'static str,
    c: &ThemeColors,
    dots: usize,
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
    for color in [&c.success, &c.warning, &c.danger].into_iter().chain(std::iter::once(&c.info).take(usize::from(dots >= 4))) {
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
        .child(li(&[Frag::T("启用壁纸时推荐使用"), Frag::B("自定义主题"), Frag::T("，以便精细调整面板 / 文字颜色，保证可读性。")]))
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
