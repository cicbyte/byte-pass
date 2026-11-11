<script setup lang="ts">
/**
 * 保险库分区（设置 → 保险库）— byte-pass 密码管理器
 *
 * 修改密码、保险库信息
 */
import { ref, computed, onMounted } from "vue";
import { useVaultStore } from "@/stores/vault";
import { changeVaultPassword, biometricStatus, biometricEnable, biometricDisable } from "@/api/vault";
import { message } from "ant-design-vue";

const vaultStore = useVaultStore();

const oldPassword = ref("");
const newPassword = ref("");
const confirmPassword = ref("");
const loading = ref(false);

// Windows Hello 快速解锁
const bioAvailable = ref(false);
const bioEnabled = ref(false);
const bioSwitching = ref(false);

onMounted(async () => {
  if (!vaultStore.vaultName) return;
  try {
    const status = await biometricStatus(vaultStore.vaultName);
    bioAvailable.value = status.available;
    bioEnabled.value = status.enabled;
  } catch (e) {
    console.error("获取快速解锁状态失败:", e);
  }
});

async function handleBioSwitch(checked: boolean | string | number) {
  const name = vaultStore.vaultName;
  if (!name || bioSwitching.value) return;
  bioSwitching.value = true;
  try {
    const res = checked
      ? await biometricEnable(name)
      : await biometricDisable(name);
    if (res.success) {
      bioEnabled.value = !!checked;
      message.success(checked ? "已启用快速解锁，下次解锁可直接验证指纹/PIN" : "已关闭快速解锁");
    } else {
      message.error(res.error || "操作失败");
    }
  } catch (e: any) {
    message.error(e.toString());
  } finally {
    bioSwitching.value = false;
  }
}

const passwordStrength = computed(() => {
  const pwd = newPassword.value;
  if (!pwd) return null;
  const len = pwd.length;
  const hasLower = /[a-z]/.test(pwd);
  const hasUpper = /[A-Z]/.test(pwd);
  const hasDigit = /[0-9]/.test(pwd);
  const hasSymbol = /[^a-zA-Z0-9]/.test(pwd);
  let score = 0;
  if (len >= 8) score++;
  if (len >= 12) score++;
  if (len >= 16) score++;
  if (hasLower) score++;
  if (hasUpper) score++;
  if (hasDigit) score++;
  if (hasSymbol) score++;
  if (score <= 2) return { text: "弱", class: "strength-weak", percent: 25 };
  if (score <= 4) return { text: "中", class: "strength-medium", percent: 50 };
  if (score <= 6) return { text: "强", class: "strength-strong", percent: 75 };
  return { text: "非常强", class: "strength-very-strong", percent: 100 };
});

const canSubmit = computed(() => {
  return (
    oldPassword.value.length > 0 &&
    newPassword.value.length >= 8 &&
    newPassword.value === confirmPassword.value &&
    newPassword.value !== oldPassword.value
  );
});

async function handleChangePassword() {
  if (newPassword.value !== confirmPassword.value) {
    message.error("两次输入的密码不一致");
    return;
  }
  if (newPassword.value.length < 8) {
    message.error("新密码长度至少 8 位");
    return;
  }
  if (newPassword.value === oldPassword.value) {
    message.error("新密码不能与旧密码相同");
    return;
  }

  loading.value = true;
  try {
    const res = await changeVaultPassword(oldPassword.value, newPassword.value);
    if (res.success) {
      message.success("密码修改成功");
      oldPassword.value = "";
      newPassword.value = "";
      confirmPassword.value = "";
    } else {
      message.error(res.error || "修改失败");
    }
  } catch (e: any) {
    message.error(e.toString());
  } finally {
    loading.value = false;
  }
}
</script>

<template>
  <section class="pane">
    <h2 class="pane-title">保险库设置</h2>

    <!-- 当前保险库信息 -->
    <div class="vault-section">
      <div class="section-head">当前保险库</div>
      <div class="vault-info">
        <div class="vault-info-row">
          <span class="vault-info-label">名称</span>
          <span class="vault-info-value">{{ vaultStore.vaultName }}</span>
        </div>
      </div>
    </div>

    <!-- Windows Hello 快速解锁 -->
    <div class="vault-section">
      <div class="section-head">快速解锁</div>
      <div class="bio-row">
        <div class="bio-info">
          <div class="bio-title">Windows Hello（指纹 / 人脸 / PIN）</div>
          <p class="hint">
            启用后解锁保险库无需输入主密码，通过系统指纹或 PIN 验证即可。
            主密钥经 Windows DPAPI 加密存储在本机，仅限当前 Windows 账户解密。
          </p>
          <p v-if="!bioAvailable" class="hint bio-warn">
            未检测到可用的 Windows Hello，请先在系统设置中录入指纹或 PIN。
          </p>
        </div>
        <a-switch
          :checked="bioEnabled"
          :disabled="!bioAvailable"
          :loading="bioSwitching"
          @change="handleBioSwitch"
        />
      </div>
    </div>

    <!-- 修改密码 -->
    <div class="vault-section">
      <div class="section-head">修改密码</div>
      <p class="hint">修改保险库的主密码。修改后需要使用新密码解锁。</p>

      <div class="password-form">
        <div class="form-row">
          <label class="form-label">当前密码</label>
          <a-input-password
            v-model:value="oldPassword"
            placeholder="请输入当前主密码"
            size="large"
          />
        </div>

        <div class="form-row">
          <label class="form-label">新密码</label>
          <a-input-password
            v-model:value="newPassword"
            placeholder="请输入新密码（至少 8 位）"
            size="large"
          />
          <div v-if="passwordStrength" class="strength-bar-wrapper">
            <div class="strength-bar">
              <div
                class="strength-bar-fill"
                :class="passwordStrength.class"
                :style="{ width: passwordStrength.percent + '%' }"
              />
            </div>
            <span :class="['strength-label', passwordStrength.class]">
              {{ passwordStrength.text }}
            </span>
          </div>
        </div>

        <div class="form-row">
          <label class="form-label">确认新密码</label>
          <a-input-password
            v-model:value="confirmPassword"
            placeholder="请再次输入新密码"
            size="large"
          />
        </div>

        <a-button
          type="primary"
          :loading="loading"
          :disabled="!canSubmit"
          @click="handleChangePassword"
        >
          修改密码
        </a-button>
      </div>
    </div>
  </section>
</template>

<script lang="ts">
export default { name: "VaultSection" };
</script>

<style scoped>
.pane-title {
  font-size: 16px;
  font-weight: 600;
  color: var(--text-primary);
  margin-bottom: var(--spacing-md);
}

.vault-section {
  padding: var(--spacing-md) 0;
  border-bottom: 1px solid var(--border-light);
}

.vault-section:last-child {
  border-bottom: none;
}

.section-head {
  font-size: 13px;
  font-weight: 600;
  color: var(--text-secondary);
  margin-bottom: 10px;
}

.hint {
  color: var(--text-tertiary);
  font-size: 12px;
  margin: 0 0 16px 0;
  line-height: 1.6;
}

.vault-info {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.vault-info-row {
  display: flex;
  align-items: center;
  gap: 12px;
}

.vault-info-label {
  font-size: 13px;
  color: var(--text-tertiary);
  min-width: 60px;
}

.vault-info-value {
  font-size: 14px;
  font-weight: 500;
  color: var(--text-primary);
  font-family: var(--font-mono, "JetBrains Mono", monospace);
}

.bio-row {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 24px;
}

.bio-info {
  flex: 1;
}

.bio-title {
  font-size: 14px;
  font-weight: 500;
  color: var(--text-primary);
  margin-bottom: 4px;
}

.bio-warn {
  color: var(--color-warning);
}

.password-form {
  display: flex;
  flex-direction: column;
  gap: 16px;
  max-width: 400px;
}

.form-row {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.form-label {
  font-size: 13px;
  font-weight: 500;
  color: var(--text-secondary);
}

.strength-bar-wrapper {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-top: 4px;
}

.strength-bar {
  flex: 1;
  height: 4px;
  background: var(--bg-input);
  border-radius: 2px;
  overflow: hidden;
}

.strength-bar-fill {
  height: 100%;
  border-radius: 2px;
  transition: width 0.3s ease, background 0.3s ease;
}

.strength-bar-fill.strength-weak {
  background: var(--color-danger);
}

.strength-bar-fill.strength-medium {
  background: var(--color-warning);
}

.strength-bar-fill.strength-strong {
  background: var(--color-success);
}

.strength-bar-fill.strength-very-strong {
  background: var(--color-primary);
}

.strength-label {
  font-size: 12px;
  font-weight: 500;
  flex-shrink: 0;
}

.strength-label.strength-weak {
  color: var(--color-danger);
}

.strength-label.strength-medium {
  color: var(--color-warning);
}

.strength-label.strength-strong {
  color: var(--color-success);
}

.strength-label.strength-very-strong {
  color: var(--color-primary);
}
</style>
