"""保险库管理测试"""
import pytest
from conftest import bp_run, unique_vault_name


@pytest.mark.vault
class TestVaultCreate:
    def test_create_vault(self, vault_env):
        assert vault_env["vault_name"].startswith("test-")

    def test_create_duplicate_vault(self, vault_env):
        result = bp_run(
            ["init", "--name", vault_env["vault_name"]],
            inputs=[vault_env["password"], vault_env["password"]],
        )
        assert result.returncode != 0 or "已存在" in result.stderr or "已存在" in result.stdout

    def test_create_vault_weak_password(self, bp_binary):
        result = bp_run(
            ["init", "--name", unique_vault_name()],
            inputs=["123", "123"],
        )
        assert result.returncode != 0


@pytest.mark.vault
class TestVaultUnlock:
    def test_unlock_correct_password(self, vault_env):
        result = bp_run(
            ["list", "--vault", vault_env["vault_name"]],
            inputs=[vault_env["password"]],
        )
        assert result.returncode == 0

    def test_unlock_wrong_password(self, vault_env):
        result = bp_run(
            ["list", "--vault", vault_env["vault_name"]],
            inputs=["wrong_password_123"],
        )
        assert result.returncode != 0 or "错误" in result.stderr

    def test_vault_list_shows_vault(self, vault_env):
        result = bp_run(["vault", "list"])
        assert result.returncode == 0
        assert vault_env["vault_name"] in result.stdout
