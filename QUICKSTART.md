# 快速开始指南 | Quick Start Guide

## 🚀 5 分钟上手

### 安装

```bash
# 构建项目
cargo build --release

# 二进制文件位置
./target/release/jsmm
```

### 基础命令速查

| 命令 | 用途 | 示例 |
|------|------|------|
| `analyze` | 分析内存使用 | `jsmm analyze -p app.js -v` |
| `detect` | 检测内存泄漏 | `jsmm detect -p app.js` |
| `report` | 生成报告 | `jsmm report -f json -o report.json` |
| `optimize` | 优化建议 | `jsmm optimize -p app.js` |

### 最常用的 3 个命令

#### 1️⃣ 分析文件内存使用

```bash
jsmm analyze --path ./src/app.js --verbose
```

#### 2️⃣ 检测内存泄漏

```bash
jsmm detect --path ./src/app.js
```

#### 3️⃣ 生成 HTML 报告

```bash
jsmm report --format html --output memory-report.html
```

## 典型工作流

```bash
# 步骤 1: 详细分析
jsmm analyze -p ./src/app.js -v

# 步骤 2: 检测问题
jsmm detect -p ./src/app.js

# 步骤 3: 获取建议
jsmm optimize -p ./src/app.js

# 步骤 4: 生成报告
jsmm report -f html -o report.html
```

## 命令行参数速记

### analyze
- `-p` = `--path` - 文件路径
- `-v` = `--verbose` - 详细输出

### detect
- `-p` = `--path` - 文件路径

### report
- `-f` = `--format` - 格式（json/html/text）
- `-o` = `--output` - 输出文件

### optimize
- `-p` = `--path` - 文件路径

## 输出格式示例

### Text 格式
```
=== Memory Usage Report ===
Total memory allocations: 1,234
Peak memory usage: 45.2 MB
Potential leaks: 0
```

### JSON 格式
```json
{
  "total_allocations": 1234,
  "peak_memory_mb": 45.2,
  "potential_leaks": 0
}
```

## 更多帮助

```bash
# 查看所有命令
jsmm --help

# 查看特定命令帮助
jsmm analyze --help
jsmm detect --help
jsmm report --help
jsmm optimize --help
```

---

💡 **提示**: 在实际使用中，建议先用 `analyze` 了解整体情况，再用 `detect` 找出问题，最后用 `optimize` 获取改进建议。
