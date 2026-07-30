"""
byte-pass 测试公共 fixtures

通过 CLI 二进制 (bp) 与 Rust 后端交互，测试完整数据流。
使用 BP_INPUT 环境变量传递输入（非交互模式）。
"""
import os
import subprocess
import uuid
import yaml
import pytest

PROJECT_ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TEST_DATA_PATH = os.path.join(os.path.dirname(__file__), "data", "test_data.yaml")

_bp_name = "bp.exe" if os.name == "nt" else "bp"
BP_BIN = os.path.join(PROJECT_ROOT, "target", "debug", _bp_name)


def load_test_data() -> dict:
    with open(TEST_DATA_PATH, "r", encoding="utf-8") as f:
        return yaml.safe_load(f)


def bp_run(args: list[str], inputs: list[str] = None, timeout: int = 30) -> subprocess.CompletedProcess:
    """运行 bp CLI 命令，inputs 为按顺序的输入行"""
    cmd = [BP_BIN] + args
    env = os.environ.copy()
    if inputs:
        env["BP_INPUT"] = "\n".join(inputs)
    return subprocess.run(
        cmd,
        capture_output=True,
        text=True,
        timeout=timeout,
        env=env,
    )


def unique_vault_name() -> str:
    return f"test-{uuid.uuid4().hex[:8]}"


@pytest.fixture(scope="session")
def test_data() -> dict:
    return load_test_data()


@pytest.fixture(scope="session")
def bp_binary():
    if not os.path.exists(BP_BIN):
        pytest.skip(f"bp 二进制不存在: {BP_BIN}，请先运行 cargo build -p byte-pass-cli")
    return BP_BIN


@pytest.fixture(scope="function")
def vault_env(bp_binary, test_data):
    """创建测试保险库，测试后自动清理"""
    vault_cfg = test_data["vault"]
    name = unique_vault_name()
    password = vault_cfg["password"]
    hint = vault_cfg.get("hint", "")

    args = ["init", "--name", name]
    if hint:
        args += ["--hint", hint]

    # init 需要：密码 + 确认密码
    result = bp_run(args, inputs=[password, password])
    assert result.returncode == 0, f"创建保险库失败: {result.stderr}\nstdout: {result.stdout}"

    yield {
        "vault_name": name,
        "password": password,
    }

    # 清理
    import pathlib
    data_dir = pathlib.Path.home() / ".cicbyte" / "apps" / "byte-pass"
    vaults_dir = data_dir / "vaults"
    for f in vaults_dir.glob(f"{name}*.bps*"):
        try:
            f.unlink()
        except Exception:
            pass
    # 从注册表移除
    registry = vaults_dir / "vaults.json"
    if registry.exists():
        try:
            import json
            vaults = json.loads(registry.read_text(encoding="utf-8"))
            vaults = [v for v in vaults if v.get("name") != name]
            registry.write_text(json.dumps(vaults, ensure_ascii=False, indent=2), encoding="utf-8")
        except Exception:
            pass


@pytest.fixture(scope="function")
def populated_vault(vault_env, test_data):
    """创建并填充测试数据的保险库"""
    name = vault_env["vault_name"]
    password = vault_env["password"]

    created_entries = []

    for entry_data in test_data["entries"]:
        # add 命令需要：主密码、标题、用户名、密码、URL、分类、备注
        inputs = [
            password,
            entry_data["title"],
            entry_data.get("username", ""),
            entry_data.get("password", ""),
            entry_data.get("url", ""),
            entry_data.get("category", ""),
            entry_data.get("note", ""),
        ]

        result = bp_run(
            ["add", "--vault", name],
            inputs=inputs,
        )

        entry_info = {**entry_data, "created": result.returncode == 0}
        if result.returncode == 0:
            for line in result.stdout.split("\n"):
                if "ID:" in line:
                    entry_info["id"] = line.split("ID:")[-1].strip().rstrip(")")
                    break
        created_entries.append(entry_info)

    yield {
        **vault_env,
        "entries": created_entries,
    }
