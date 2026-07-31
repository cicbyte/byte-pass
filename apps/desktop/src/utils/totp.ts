/**
 * TOTP 工具函数
 *
 * 使用 otpauth 库在前端实现 TOTP 算法，避免每秒调用后端 IPC
 */
import * as OTPAuth from "otpauth";

/**
 * 生成 TOTP 验证码
 * @param secret Base32 编码的密钥
 * @returns 验证码和剩余秒数
 */
export function generateTotp(secret: string): { code: string; remaining: number } {
  try {
    // 创建 TOTP 对象
    const totp = new OTPAuth.TOTP({
      issuer: "byte-pass",
      label: "byte-pass",
      algorithm: "SHA1",
      digits: 6,
      period: 30,
      secret: OTPAuth.Secret.fromBase32(secret),
    });

    // 生成验证码
    const code = totp.generate();

    // 计算剩余秒数
    const epoch = Math.floor(Date.now() / 1000);
    const remaining = 30 - (epoch % 30);

    return { code, remaining };
  } catch (e) {
    console.error("生成 TOTP 失败:", e);
    return { code: "", remaining: 0 };
  }
}

/**
 * 验证 TOTP 验证码
 * @param secret Base32 编码的密钥
 * @param code 验证码
 * @returns 是否有效
 */
export function validateTotp(secret: string, code: string): boolean {
  try {
    const totp = new OTPAuth.TOTP({
      issuer: "byte-pass",
      label: "byte-pass",
      algorithm: "SHA1",
      digits: 6,
      period: 30,
      secret: OTPAuth.Secret.fromBase32(secret),
    });

    // 验证验证码（允许前后 1 个时间窗口的误差）
    const delta = totp.validate({ token: code, window: 1 });
    return delta !== null;
  } catch (e) {
    console.error("验证 TOTP 失败:", e);
    return false;
  }
}
