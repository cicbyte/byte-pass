"""密码生成测试"""
import pytest
from conftest import bp_run


class TestPasswordGenerate:
    def test_generate_default(self):
        result = bp_run(["gen"])
        assert result.returncode == 0
        pw = result.stdout.strip()
        assert len(pw) == 20

    def test_generate_length(self):
        result = bp_run(["gen", "--len", "32"])
        assert result.returncode == 0
        assert len(result.stdout.strip()) == 32

    def test_generate_no_symbols(self):
        result = bp_run(["gen", "--no-symbols"])
        assert result.returncode == 0
        pw = result.stdout.strip()
        assert not any(c in pw for c in "!@#$%^&*()_+-=[]{}|;:,.<>?")

    def test_generate_no_ambiguous(self):
        result = bp_run(["gen", "--no-ambig"])
        assert result.returncode == 0
        pw = result.stdout.strip()
        for c in "l1I0O":
            assert c not in pw

    def test_generate_min_length(self):
        result = bp_run(["gen", "--len", "8"])
        assert result.returncode == 0
        assert len(result.stdout.strip()) == 8

    def test_generate_max_length(self):
        result = bp_run(["gen", "--len", "128"])
        assert result.returncode == 0
        assert len(result.stdout.strip()) == 128

    def test_generate_randomness(self):
        passwords = set()
        for _ in range(5):
            result = bp_run(["gen", "--len", "20"])
            passwords.add(result.stdout.strip())
        assert len(passwords) >= 4

    def test_generate_charset_coverage(self, test_data):
        for opts in test_data["password_gen"]["valid_options"]:
            args = ["gen", "--len", str(opts["length"])]
            if not opts.get("use_symbols", True):
                args.append("--no-symbols")
            if opts.get("exclude_ambiguous", False):
                args.append("--no-ambig")
            result = bp_run(args)
            assert result.returncode == 0
            assert len(result.stdout.strip()) == opts["length"]


class TestPasswordPassphrase:
    def test_passphrase_basic(self):
        result = bp_run(["gen", "-p", "-w", "4"])
        assert result.returncode == 0
        words = result.stdout.strip().split("-")
        assert len(words) == 4

    def test_passphrase_custom_separator(self):
        result = bp_run(["gen", "-p", "-w", "3", "--separator", "."])
        assert result.returncode == 0
        words = result.stdout.strip().split(".")
        assert len(words) == 3

    def test_passphrase_word_count(self):
        for count in [3, 5, 8]:
            result = bp_run(["gen", "-p", "-w", str(count)])
            assert result.returncode == 0
            words = result.stdout.strip().split("-")
            assert len(words) == count
