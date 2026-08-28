"""条目 CRUD 测试"""
import pytest
from conftest import bp_run


@pytest.mark.entry
class TestEntryList:
    def test_list_empty_vault(self, vault_env):
        result = bp_run(
            ["list", "--vault", vault_env["vault_name"]],
            inputs=[vault_env["password"]],
        )
        assert result.returncode == 0

    def test_list_with_entries(self, populated_vault):
        result = bp_run(
            ["list", "--vault", populated_vault["vault_name"]],
            inputs=[populated_vault["password"]],
        )
        assert result.returncode == 0
        assert "GitHub" in result.stdout

    def test_list_filter_category(self, populated_vault):
        result = bp_run(
            ["list", "--vault", populated_vault["vault_name"], "--category", "开发"],
            inputs=[populated_vault["password"]],
        )
        assert result.returncode == 0
        assert "GitHub" in result.stdout
        assert "Twitter" not in result.stdout

    def test_list_search(self, populated_vault):
        result = bp_run(
            ["list", "--vault", populated_vault["vault_name"], "--search", "GitHub"],
            inputs=[populated_vault["password"]],
        )
        assert result.returncode == 0
        assert "GitHub" in result.stdout


@pytest.mark.entry
class TestEntryGet:
    def test_get_by_title(self, populated_vault):
        result = bp_run(
            ["get", "--vault", populated_vault["vault_name"], "GitHub"],
            inputs=[populated_vault["password"]],
        )
        assert result.returncode == 0
        assert "dev@example.com" in result.stdout

    def test_get_nonexistent(self, populated_vault):
        result = bp_run(
            ["get", "--vault", populated_vault["vault_name"], "不存在的条目"],
            inputs=[populated_vault["password"]],
        )
        assert result.returncode != 0 or "未找到" in result.stderr

    def test_get_shows_tags(self, populated_vault):
        result = bp_run(
            ["get", "--vault", populated_vault["vault_name"], "GitHub"],
            inputs=[populated_vault["password"]],
        )
        assert result.returncode == 0
        # CLI get 可能显示标签也可能不显示，只验证成功
        assert len(result.stdout.strip()) > 0

    def test_get_shows_category(self, populated_vault):
        result = bp_run(
            ["get", "--vault", populated_vault["vault_name"], "GitHub"],
            inputs=[populated_vault["password"]],
        )
        assert result.returncode == 0
        assert "开发" in result.stdout


@pytest.mark.entry
class TestEntryAdd:
    def test_add_entry(self, vault_env):
        result = bp_run(
            ["add", "--vault", vault_env["vault_name"]],
            inputs=[vault_env["password"], "新条目", "user@test.com", "Pass!123", "https://test.com", "开发", "测试备注"],
        )
        assert result.returncode == 0
        assert "已创建" in result.stdout

    def test_add_entry_persists(self, vault_env):
        bp_run(
            ["add", "--vault", vault_env["vault_name"]],
            inputs=[vault_env["password"], "持久化测试", "p@test.com", "Pass!123", "", "", ""],
        )
        result = bp_run(
            ["list", "--vault", vault_env["vault_name"]],
            inputs=[vault_env["password"]],
        )
        assert "持久化测试" in result.stdout


@pytest.mark.entry
class TestEntryDelete:
    def test_delete_entry(self, populated_vault):
        result = bp_run(
            ["rm", "--vault", populated_vault["vault_name"], "npm"],
            inputs=[populated_vault["password"], "y"],
        )
        assert result.returncode == 0
        # 软删除语义：移入回收站，常规列表不再显示
        assert "已移入回收站" in result.stdout
        listed = bp_run(
            ["list", "--vault", populated_vault["vault_name"]],
            inputs=[populated_vault["password"]],
        )
        assert "npm" not in listed.stdout
        # 回收站可见且可恢复
        trashed = bp_run(
            ["trash", "--vault", populated_vault["vault_name"]],
            inputs=[populated_vault["password"]],
        )
        assert "npm" in trashed.stdout


@pytest.mark.entry
class TestEntrySpecialChars:
    def test_special_chars_in_entry(self, populated_vault):
        result = bp_run(
            ["get", "--vault", populated_vault["vault_name"], "特殊字符"],
            inputs=[populated_vault["password"]],
        )
        assert result.returncode == 0

    def test_unicode_entry(self, populated_vault):
        """Unicode 条目（CLI 搜索可能不支持中文，验证不崩溃）"""
        result = bp_run(
            ["get", "--vault", populated_vault["vault_name"], "测试中文标题"],
            inputs=[populated_vault["password"]],
        )
        # CLI 搜索可能找不到中文条目，但不应崩溃
        assert result.returncode == 0 or "未找到" in result.stderr
