//! wallpaper_files —— 壁纸文件管理 + 成图流水线（纯逻辑，不依赖界面；单测在 tests/logic.rs）。
//!
//! 与 Tauri 版 commands/wallpaper.rs 同一套规则：文件放数据目录 `wallpapers/`，上传 = 复制成
//! `{unix 秒}-{原文件名}`（时间戳前缀防同名覆盖），列表只认图片扩展名、按修改时间倒序，
//! 删除拒绝带分隔符 / `..` / 非图片扩展名的名字。三个文件操作吃的都是壁纸目录本身
//! （数据目录用 [`dir`] 换算）。
//!
//! 成图流水线对齐 AppLayout 的 `.wp-layer`：`background-size: cover` + `filter: blur(Npx) saturate(1.1)`。
//! cover 由绘制时的 ObjectFit::Cover 做；这里负责解码、长边封顶、提饱和、高斯模糊。
//! AVIF 在 image 里只有编码器，解不了——所以原生壁纸不支持 AVIF（列表照列，只是选不中图）。

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use image::imageops::FilterType;
use image::{ImageFormat, ImageReader, Limits, RgbaImage};

/// 允许的壁纸扩展名（小写，不含点）；顺序同原版文件选择框
pub const EXTS: &[&str] = &["jpg", "jpeg", "png", "webp", "gif", "bmp", "avif"];

/// 成品图长边上限（再大也看不出来，纹理却按面积涨）
pub const MAX_LONG: u32 = 2560;

/// 缩略图尺寸（96×60 的 2 倍，高分屏也清楚）
pub const THUMB: (u32, u32) = (192, 120);

/// 壁纸目录：`<data>/wallpapers`
pub fn dir(data_dir: &Path) -> PathBuf {
    data_dir.join("wallpapers")
}

/// 扩展名是否在壁纸白名单内（大小写不敏感）
pub fn is_wallpaper(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    EXTS.contains(&ext.as_str())
}

/// 上传壁纸：把图片复制进 `data/wallpapers/`，返回新文件名。
/// 收之前先解一遍，解不出的（比如 AVIF）不收——省得选做壁纸后是一片空白。
pub fn upload(dir: &Path, src: &Path) -> Result<String, String> {
    if !is_wallpaper(src) {
        return Err("不支持的图片格式".to_string());
    }
    let bytes = std::fs::read(src).map_err(|e| e.to_string())?;
    // 验图用小尺寸解：只为确认解得开
    decode(&bytes, 64)?;
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let stem = src.file_name().and_then(|n| n.to_str()).unwrap_or("wallpaper");
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let filename = format!("{ts}-{stem}");
    std::fs::copy(src, dir.join(&filename)).map_err(|e| e.to_string())?;
    Ok(filename)
}

/// 全部壁纸文件名（仅图片扩展名，按修改时间倒序）
pub fn list(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut entries: Vec<(String, SystemTime)> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if !path.is_file() || !is_wallpaper(&path) {
                return None;
            }
            let modified = entry
                .metadata()
                .ok()
                .and_then(|m| m.modified().ok())
                .unwrap_or(UNIX_EPOCH);
            Some((entry.file_name().to_str()?.to_string(), modified))
        })
        .collect();
    entries.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    entries.into_iter().map(|(n, _)| n).collect()
}

/// 删除指定壁纸（防路径穿越：拒绝分隔符 / `..`；必须是壁纸扩展名）。
/// 文件已不在也算成功（同原版）。
pub fn delete(dir: &Path, filename: &str) -> Result<(), String> {
    if filename.contains('/') || filename.contains('\\') || filename.contains("..") {
        return Err("非法文件名".to_string());
    }
    let path = dir.join(filename);
    if !is_wallpaper(&path) {
        return Err("仅可删除壁纸文件".to_string());
    }
    if path.exists() {
        std::fs::remove_file(&path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// 解码一张壁纸，做成成品底图：长边封顶 [`MAX_LONG`]、提饱和 1.1（`filter: saturate(1.1)`）。
/// 动图（GIF / 动态 WebP）取第一帧。
pub fn load(path: &Path) -> Result<RgbaImage, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let mut img = decode(&bytes, MAX_LONG)?;
    saturate(&mut img, 1.1);
    Ok(img)
}

/// 在成品底图上加高斯模糊，等效 `filter: blur({blur}px)`；`blur = 0` 原样返回
pub fn blurred(base: &RgbaImage, blur: u32) -> RgbaImage {
    if blur == 0 {
        return base.clone();
    }
    // 先按比例缩小再做模糊：等效大半径，代价只有零头（成品会放大绘制，模糊图看不出差别）。
    // 模糊越大缩得越多；sigma 控制在 10 以内，核长度有限
    let k = blur.clamp(1, 4);
    let (w, h) = base.dimensions();
    let small = image::imageops::resize(base, (w / k).max(1), (h / k).max(1), FilterType::Triangle);
    image::imageops::blur(&small, blur as f32 / k as f32)
}

/// 缩略图：等比缩放后居中裁成 [`THUMB`]（`background-size: cover` 的取景）
pub fn thumb(path: &Path) -> Result<RgbaImage, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let img = decode(&bytes, THUMB.0)?;
    let (w, h) = img.dimensions();
    // 盖满缩略图所需的缩放比（取长边对得上的那个方向）
    let scale = (THUMB.0 as f32 / w as f32).max(THUMB.1 as f32 / h as f32);
    let (nw, nh) = (((w as f32 * scale).round() as u32).max(THUMB.0), ((h as f32 * scale).round() as u32).max(THUMB.1));
    let resized = image::imageops::resize(&img, nw, nh, FilterType::Triangle);
    Ok(image::imageops::crop_imm(&resized, (nw - THUMB.0) / 2, (nh - THUMB.1) / 2, THUMB.0, THUMB.1).to_image())
}

/// 解码 + 长边封顶到 `cap`（缩图走 thumbnail：大图快很多）。
/// image 0.25 的 JPEG 解码器没暴露降采样解码，只能整张解出来再缩
fn decode(bytes: &[u8], cap: u32) -> Result<RgbaImage, String> {
    let fmt = image::guess_format(bytes).map_err(|_| "无法识别的图片格式".to_string())?;
    if fmt == ImageFormat::Avif {
        return Err("原生版暂不支持 AVIF 壁纸".to_string());
    }
    let mut reader = ImageReader::with_format(std::io::Cursor::new(bytes), fmt);
    let mut limits = Limits::default();
    limits.max_image_width = Some(16_384);
    limits.max_image_height = Some(16_384);
    limits.max_alloc = Some(128 * 1024 * 1024);
    reader.limits(limits);
    let mut img = reader.decode().map_err(|e| e.to_string())?.to_rgba8();
    let (w, h) = img.dimensions();
    let long = w.max(h);
    if long > cap {
        img = image::imageops::thumbnail(&img, (w * cap + long - 1) / long, (h * cap + long - 1) / long);
    }
    Ok(img)
}

/// 饱和度调整（CSS `saturate(k)`：各通道朝 luma 收拢 / 外扩）
fn saturate(img: &mut RgbaImage, k: f32) {
    for px in img.pixels_mut() {
        let [r, g, b, _] = px.0;
        let luma = 0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b);
        for c in &mut px.0[..3] {
            *c = (luma + (f32::from(*c) - luma) * k).round().clamp(0., 255.) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bl-wp-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// 生成一张纯色测试图（.jpg 存 RGB，其余存 RGBA）
    fn pic(path: &Path, w: u32, h: u32, rgb: [u8; 3]) {
        let img = if path.extension().is_some_and(|e| e == "jpg") {
            image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(w, h, image::Rgb(rgb)))
        } else {
            image::DynamicImage::ImageRgba8(RgbaImage::from_pixel(w, h, image::Rgba([rgb[0], rgb[1], rgb[2], 255])))
        };
        img.save(path).unwrap();
    }

    #[test]
    fn upload_copies_with_timestamp_prefix_and_rejects_non_images() {
        let root = tmp("upload");
        let d = dir(&root);
        let src = root.join("photo.png");
        pic(&src, 16, 16, [200, 40, 40]);

        let name = upload(&d, &src).unwrap();
        assert!(name.ends_with("-photo.png"), "{name}");
        assert!(name.split('-').next().unwrap().parse::<u64>().is_ok(), "时间戳前缀：{name}");
        assert!(d.join(&name).is_file());
        assert!(src.is_file(), "源文件保留");
        assert_eq!(list(&d), vec![name.clone()]);

        let txt = root.join("note.txt");
        std::fs::write(&txt, b"hi").unwrap();
        assert_eq!(upload(&d, &txt).unwrap_err(), "不支持的图片格式");
        // 扩展名对、内容不是图：不收
        let fake = root.join("fake.png");
        std::fs::write(&fake, b"not a png").unwrap();
        assert!(upload(&d, &fake).is_err());
        assert_eq!(list(&d).len(), 1);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn delete_guards_traversal_and_only_removes_images() {
        let root = tmp("delete");
        let d = dir(&root);
        std::fs::create_dir_all(&d).unwrap();
        pic(&d.join("a.png"), 4, 4, [0, 0, 0]);
        std::fs::write(d.join("notes.txt"), b"x").unwrap();
        assert_eq!(delete(&d, "../a.png").unwrap_err(), "非法文件名");
        assert_eq!(delete(&d, "sub\\a.png").unwrap_err(), "非法文件名");
        assert_eq!(delete(&d, "notes.txt").unwrap_err(), "仅可删除壁纸文件");
        assert!(d.join("notes.txt").is_file());
        delete(&d, "a.png").unwrap();
        assert!(!d.join("a.png").exists());
        // 已经不在的也算成功（同原版）
        delete(&d, "a.png").unwrap();
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn list_is_images_only_newest_first() {
        let root = tmp("list");
        let d = dir(&root);
        std::fs::create_dir_all(&d).unwrap();
        pic(&d.join("old.png"), 4, 4, [1, 2, 3]);
        std::fs::write(d.join("skip.txt"), b"x").unwrap();
        std::fs::create_dir_all(d.join("nested.png")).unwrap();
        pic(&d.join("new.jpg"), 4, 4, [9, 9, 9]);
        assert_eq!(list(&d), vec!["new.jpg".to_string(), "old.png".to_string()]);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn blur_keeps_colours_and_shrinks() {
        let mut img = RgbaImage::from_pixel(200, 120, image::Rgba([100, 150, 200, 255]));
        assert_eq!(blurred(&img, 0).dimensions(), (200, 120));
        let soft = blurred(&img, 8);
        assert!(soft.width() <= 100 && soft.height() <= 60, "{:?}", soft.dimensions());
        let mid = soft.get_pixel(soft.width() / 2, soft.height() / 2).0;
        for (got, want) in mid[..3].iter().zip([100u8, 150, 200]) {
            assert!((i32::from(*got) - i32::from(want)).abs() <= 1, "{mid:?}");
        }
        // 原版 CSS 模糊会让层的四边淡出（采样到层外）；这里边缘不透，盖满窗口
        assert_eq!(soft.get_pixel(0, 0).0[3], 255);

        saturate(&mut img, 1.1);
        let c = img.get_pixel(0, 0).0;
        assert!(c[0] < 100 && c[2] > 200, "saturate(1.1)：{c:?}");
    }

    #[test]
    fn thumb_covers_16_by_10() {
        let root = tmp("thumb");
        let wide = root.join("wide.png");
        pic(&wide, 400, 100, [10, 20, 30]);
        let t = thumb(&wide).unwrap();
        assert_eq!(t.dimensions(), THUMB);
        assert_eq!(&t.get_pixel(3, 3).0[..3], &[10, 20, 30]);
        let tall = root.join("tall.png");
        pic(&tall, 50, 400, [200, 200, 200]);
        assert_eq!(thumb(&tall).unwrap().dimensions(), THUMB);
        let _ = std::fs::remove_dir_all(&root);
    }
}
