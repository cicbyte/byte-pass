# byte-pass 测试套件

## 环境准备

```bash
# 安装 uv（如未安装）
pip install uv

# 安装依赖
cd tests
uv sync

# 构建 CLI 二进制
cargo build -p byte-pass-cli
```

## 运行测试

```bash
cd tests

# 运行全部测试
uv run pytest

# 运行特定标记的测试
uv run pytest -m vault        # 保险库测试
uv run pytest -m entry        # 条目测试
uv run pytest -m export       # 导入导出测试

# 运行特定文件
uv run pytest test_vault.py
uv run pytest test_generator.py

# 详细输出
uv run pytest -v --tb=long

# 跳过慢速测试
uv run pytest -m "not slow"
```

## 测试数据

`data/test_data.yaml` 包含：
- 18 个测试条目（覆盖 5 个分类、5 种标签）
- 特殊字符、Unicode、空字段边界测试
- 密码生成参数矩阵
- TOTP 测试数据
- 导入测试数据

## 目录结构

```
tests/
├── pyproject.toml          # uv 项目配置
├── conftest.py             # pytest fixtures
├── data/
│   └── test_data.yaml      # 测试数据
├── test_vault.py           # 保险库 CRUD
├── test_entry.py           # 条目 CRUD
├── test_generator.py       # 密码生成
├── test_export.py          # 导入导出
└── test_cli.py             # CLI 通用
```
