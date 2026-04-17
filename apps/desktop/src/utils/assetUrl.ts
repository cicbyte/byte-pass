/**
 * 资产 URL 工具
 *
 * 资产在笔记 markdown 中以 token `asset://{md5}` 持久化（不存绝对路径，换机/备份恢复不断链）。
 * 渲染时把 token 解析为 webview 可访问的 convertFileSrc(分桶绝对路径)。
 *
 * 分桶规则（须与后端 storage.rs 保持一致）：
 *   原图：  {dataDir}/assets/{md5[0:2]}/{md5[2:4]}/{md5[4:]}.{ext}
 *   缩略图：同目录 {md5[4:]}_thumb.webp
 */
import { convertFileSrc } from "@tauri-apps/api/core";

export const ASSET_PREFIX = "asset://";

/** 生成引用 token */
export function assetToken(md5: string): string {
  return `${ASSET_PREFIX}${md5}`;
}

/** 资产原图绝对路径 */
export function md5ToAssetPath(dataDir: string, md5: string, ext: string): string {
  return `${dataDir}/assets/media/${md5.slice(0, 2)}/${md5.slice(2, 4)}/${md5.slice(4)}.${ext}`;
}

/** 资产缩略图绝对路径（统一 webp） */
export function md5ToThumbPath(dataDir: string, md5: string): string {
  return `${dataDir}/assets/media/${md5.slice(0, 2)}/${md5.slice(2, 4)}/${md5.slice(4)}_thumb.webp`;
}

/** 资产原图的 webview URL */
export function assetUrl(dataDir: string, md5: string, ext: string): string {
  return convertFileSrc(md5ToAssetPath(dataDir, md5, ext));
}

/** 资产缩略图的 webview URL */
export function thumbUrl(dataDir: string, md5: string): string {
  return convertFileSrc(md5ToThumbPath(dataDir, md5));
}

/**
 * 把 `asset://{md5}` token 转为 webview 可访问 URL；非 asset:// 原样返回。
 *
 * @param extOf 由调用方提供的 md5→ext 查询（通常来自 assetStore.extMap）
 */
export function resolveAssetToken(
  url: string,
  dataDir: string,
  extOf: (md5: string) => string | undefined,
): string {
  if (!url.startsWith(ASSET_PREFIX)) return url;
  const md5 = url.slice(ASSET_PREFIX.length);
  if (!/^[0-9a-f]{32}$/.test(md5)) return url;
  const ext = extOf(md5) ?? "bin";
  return convertFileSrc(md5ToAssetPath(dataDir, md5, ext));
}
