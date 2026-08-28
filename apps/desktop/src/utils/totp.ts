/**
 * TOTP 工具函数
 *
 * 使用 otpauth 库在前端实现 TOTP 算法，避免每秒调用后端 IPC。
 *
 * secret 支持两种格式（与 Rust 端 crates/core/src/commands/totp.rs 保持一致）：
 * - otpauth://totp/... URI：解析 algorithm（SHA1/SHA256/SHA512）、digits、period
 * - 纯 Base32 字符串：默认 SHA1 / 6 位 / 30 秒
 */
import * as OTPAuth from "otpauth";

/** 由存储的 secret 构建 TOTP 实例，格式非法返回 null */
function makeTotp(secret: string): OTPAuth.TOTP | null {
  const s = secret.trim();
  try {
    if (s.toLowerCase().startsWith("otpauth://")) {
      const parsed = OTPAuth.URI.parse(s);
      if (parsed instanceof OTPAuth.TOTP) return parsed;
      // HOTP（基于计数器）不支持实时验证码
      return null;
    }
    return new OTPAuth.TOTP({
      issuer: "byte-pass",
      label: "byte-pass",
      algorithm: "SHA1",
      digits: 6,
      period: 30,
      secret: OTPAuth.Secret.fromBase32(s),
    });
  } catch (e) {
    console.error("TOTP secret 解析失败:", e);
    return null;
  }
}

/** 剩余秒数（按实例周期计算，兼容非 30 秒周期） */
function remainingSeconds(period: number): number {
  const epoch = Math.floor(Date.now() / 1000);
  return period - (epoch % period);
}

/**
 * 生成 TOTP 验证码
 * @param secret Base32 密钥或 otpauth:// URI
 */
export function generateTotp(secret: string): { code: string; remaining: number } {
  const totp = makeTotp(secret);
  if (!totp) return { code: "", remaining: 0 };
  try {
    const code = totp.generate();
    return { code, remaining: remainingSeconds(totp.period) };
  } catch (e) {
    console.error("生成 TOTP 失败:", e);
    return { code: "", remaining: 0 };
  }
}

/**
 * 验证 TOTP 验证码
 * @param secret Base32 密钥或 otpauth:// URI
 * @param code 验证码
 */
export function validateTotp(secret: string, code: string): boolean {
  const totp = makeTotp(secret);
  if (!totp) return false;
  try {
    const delta = totp.validate({ token: code, window: 1 });
    return delta !== null;
  } catch (e) {
    console.error("验证 TOTP 失败:", e);
    return false;
  }
}
