"""CLI 通用测试"""
import os
import pytest
from conftest import bp_run


class TestCLIHelp:
    """CLI 帮助和版本"""

    def test_help(self, bp_binary):
        """--help 应显示用法"""
        result = bp_run(["--help"])
        assert result.returncode == 0
        assert "byte-pass" in result.stdout.lower() or "bp" in result.stdout.lower()

    def test_version(self, bp_binary):
        """--version 应显示版本"""
        result = bp_run(["--version"])
        assert result.returncode == 0
        assert "0.1.0" in result.stdout

    def test_unknown_command(self, bp_binary):
        """未知命令应报错"""
        result = bp_run(["unknowncmd"])
        assert result.returncode != 0

    def test_vault_subcommand_help(self, bp_binary):
        """vault 子命令帮助"""
        result = bp_run(["vault", "--help"])
        assert result.returncode == 0


class TestCLIVault:
    """CLI 保险库子命令"""

    def test_vault_list(self, bp_binary):
        """vault list 应返回成功"""
        result = bp_run(["vault", "list"])
        assert result.returncode == 0
