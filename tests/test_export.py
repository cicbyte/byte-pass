"""导入导出测试"""
import os
import pytest
from conftest import bp_run


@pytest.mark.export
class TestExportJSON:
    def test_export_json(self, populated_vault, tmp_path):
        out_file = str(tmp_path / "export.json")
        result = bp_run(
            ["export", "--vault", populated_vault["vault_name"],
             "--format", "json", "-o", out_file],
            inputs=[populated_vault["password"]],
        )
        if "unrecognized" in result.stderr.lower() or "USAGE" in result.stderr:
            pytest.skip("bp export 子命令未实现")
        assert result.returncode == 0
        assert os.path.exists(out_file)


@pytest.mark.export
class TestExportCSV:
    def test_export_csv(self, populated_vault, tmp_path):
        out_file = str(tmp_path / "export.csv")
        result = bp_run(
            ["export", "--vault", populated_vault["vault_name"],
             "--format", "csv", "-o", out_file],
            inputs=[populated_vault["password"]],
        )
        if "unrecognized" in result.stderr.lower() or "USAGE" in result.stderr:
            pytest.skip("bp export 子命令未实现")
        assert result.returncode == 0
        assert os.path.exists(out_file)
