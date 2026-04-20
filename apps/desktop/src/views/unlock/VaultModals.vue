<script setup lang="ts">
/**
 * 保险库弹窗组件（创建 + 导入）
 */
import PasswordStrengthBar from "./PasswordStrengthBar.vue";

const props = defineProps<{
  createOpen: boolean;
  createLoading: boolean;
  createName: string;
  createPassword: string;
  createConfirm: string;
  createHint: string;
  importOpen: boolean;
  importLoading: boolean;
  importPath: string;
  importName: string;
}>();

const emit = defineEmits<{
  "update:createOpen": [v: boolean];
  "update:createName": [v: string];
  "update:createPassword": [v: string];
  "update:createConfirm": [v: string];
  "update:createHint": [v: string];
  create: [];
  "update:importOpen": [v: boolean];
  "update:importName": [v: string];
  import: [];
}>();
</script>

<template>
  <a-modal
    :open="createOpen"
    @update:open="emit('update:createOpen', $event)"
    title="新建保险库"
    :confirm-loading="createLoading"
    @ok="emit('create')"
    @cancel="emit('update:createOpen', false)"
  >
    <a-form layout="vertical">
      <a-form-item label="保险库名称">
        <a-input :value="createName" @update:value="emit('update:createName', $event)" placeholder="例如：个人、工作" autofocus />
      </a-form-item>
      <a-form-item label="主密码">
        <a-input-password :value="createPassword" @update:value="emit('update:createPassword', $event)" placeholder="至少 8 位" />
        <PasswordStrengthBar :password="createPassword" />
      </a-form-item>
      <a-form-item label="确认密码">
        <a-input-password :value="createConfirm" @update:value="emit('update:createConfirm', $event)" placeholder="请再次输入主密码" />
      </a-form-item>
      <a-form-item label="密码提示（可选）">
        <a-input :value="createHint" @update:value="emit('update:createHint', $event)" placeholder="帮助你记住密码的提示" />
      </a-form-item>
    </a-form>
  </a-modal>

  <a-modal
    :open="importOpen"
    @update:open="emit('update:importOpen', $event)"
    title="导入保险库"
    :confirm-loading="importLoading"
    @ok="emit('import')"
    @cancel="emit('update:importOpen', false)"
  >
    <a-form layout="vertical">
      <a-form-item label="源文件">
        <a-input :value="importPath" disabled />
      </a-form-item>
      <a-form-item label="保险库名称">
        <a-input :value="importName" @update:value="emit('update:importName', $event)" placeholder="为导入的保险库命名" autofocus @pressEnter="emit('import')" />
      </a-form-item>
    </a-form>
  </a-modal>
</template>
