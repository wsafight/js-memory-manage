# JSMM - JavaScript Memory Management Tool

一个用 Rust 编写的强大命令行工具，用于分析、检测和优化 JavaScript 代码的内存使用情况。

## 功能特性

- 🔍 **内存分析** - 深入分析 JavaScript 代码的内存使用模式
- 🐛 **泄漏检测** - 自动检测常见的内存泄漏问题
- 📊 **报告生成** - 支持多种格式（JSON、HTML、Text）的报告输出
- 💡 **优化建议** - 提供针对性的内存优化建议

## 安装

### 从源码构建

```bash
# 克隆仓库
git clone <repository-url>
cd js-memory-manage

# 构建项目
cargo build --release

# 安装到系统
cargo install --path .
```

构建完成后，可执行文件位于 `target/release/jsmm`

## 使用方法

### 基本用法

```bash
jsmm <COMMAND> [OPTIONS]
```

### 查看帮助

```bash
# 查看所有命令
jsmm --help

# 查看特定命令的帮助
jsmm analyze --help
```

## 命令详解

### 1. analyze - 内存分析

分析 JavaScript 文件的内存使用情况，包括内存分配、对象引用和闭包使用。

**基本用法：**
```bash
jsmm analyze --path <FILE_PATH>
```

**选项：**
- `-p, --path <PATH>` - JavaScript 文件或项目路径（必需）
- `-v, --verbose` - 显示详细分析信息

**示例：**

```bash
# 基本分析
jsmm analyze --path ./src/app.js

# 详细分析
jsmm analyze --path ./src/app.js --verbose
```

**输出示例：**
```
Analyzing JavaScript memory usage...
Path: ./src/app.js

Detailed Analysis:
  ✓ Scanning for memory allocations...
  ✓ Checking object references...
  ✓ Analyzing closure usage...

Analysis complete!
```

---

### 2. detect - 内存泄漏检测

扫描 JavaScript 代码，检测可能导致内存泄漏的问题。

**检测项目包括：**
- 未清理的事件监听器
- 循环引用
- 未清除的定时器（setInterval/setTimeout）
- 全局变量累积
- 分离的 DOM 节点

**基本用法：**
```bash
jsmm detect --path <FILE_PATH>
```

**选项：**
- `-p, --path <PATH>` - JavaScript 文件路径（必需）

**示例：**

```bash
jsmm detect --path ./src/components/header.js
```

**输出示例：**
```
Detecting memory leaks...
Scanning: ./src/components/header.js

No memory leaks detected!
```

---

### 3. report - 生成内存报告

生成详细的内存使用报告，支持多种输出格式。

**基本用法：**
```bash
jsmm report [OPTIONS]
```

**选项：**
- `-f, --format <FORMAT>` - 输出格式：`json`、`html`、`text`（默认：`text`）
- `-o, --output <PATH>` - 输出文件路径（可选，默认输出到终端）

**示例：**

```bash
# 在终端显示文本报告
jsmm report

# 生成 JSON 格式报告
jsmm report --format json --output report.json

# 生成 HTML 格式报告
jsmm report --format html --output report.html

# 生成文本格式报告
jsmm report --format text --output report.txt
```

**输出示例（终端）：**
```
Generating memory usage report...
Format: text

=== Memory Usage Report ===
Total memory allocations: 1,234
Peak memory usage: 45.2 MB
Potential leaks: 0
```

**JSON 格式示例：**
```json
{
  "total_allocations": 1234,
  "peak_memory_mb": 45.2,
  "potential_leaks": 0
}
```

---

### 4. optimize - 优化建议

分析代码并提供针对性的内存优化建议。

**建议类别：**
- 缓存优化（WeakMap/WeakSet）
- 事件监听器清理
- 对象池化（Object Pooling）
- 闭包优化
- 数组优化
- DOM 操作优化

**基本用法：**
```bash
jsmm optimize --path <FILE_PATH>
```

**选项：**
- `-p, --path <PATH>` - JavaScript 文件路径（必需）

**示例：**

```bash
jsmm optimize --path ./src/utils/cache.js
```

**输出示例：**
```
Analyzing code for optimization opportunities...
File: ./src/utils/cache.js

Suggestions:
  1. Use WeakMap for caching to prevent memory leaks
  2. Remove unused event listeners
  3. Consider using object pooling for frequently created objects
```

---

## 项目结构

```
src/
├── main.rs                 # 主入口
├── cli.rs                  # CLI 参数定义
├── commands/               # 命令处理模块
│   ├── mod.rs
│   ├── analyze.rs         # analyze 命令
│   ├── detect.rs          # detect 命令
│   ├── report.rs          # report 命令
│   └── optimize.rs        # optimize 命令
├── analyzer.rs            # 内存分析引擎
├── detector.rs            # 泄漏检测引擎
├── reporter.rs            # 报告生成器
├── optimizer.rs           # 优化建议生成器
└── utils.rs               # 工具函数库
```

## 技术栈

- **Rust** - 系统编程语言，保证性能和安全性
- **clap 4.5** - 命令行参数解析（使用 derive 宏）
- **anyhow 1.0** - 错误处理
- **colored 2.1** - 彩色终端输出

## 开发

### 运行测试

```bash
cargo test
```

### 开发模式运行

```bash
# 运行命令
cargo run -- analyze --path test.js

# 带详细信息
cargo run -- analyze --path test.js --verbose
```

### 代码检查

```bash
# 检查代码
cargo check

# 代码格式化
cargo fmt

# 代码规范检查
cargo clippy
```

## 使用场景

### 场景 1：项目内存审计

```bash
# 分析主要文件
jsmm analyze --path ./src/app.js --verbose

# 检测泄漏
jsmm detect --path ./src/app.js

# 生成详细报告
jsmm report --format html --output audit-report.html
```

### 场景 2：性能优化

```bash
# 获取优化建议
jsmm optimize --path ./src/performance-critical.js

# 分析内存使用
jsmm analyze --path ./src/performance-critical.js --verbose

# 生成对比报告
jsmm report --format json --output before-optimization.json
```

### 场景 3：CI/CD 集成

```bash
# 在 CI 流程中检测内存泄漏
jsmm detect --path ./src/**/*.js || exit 1

# 生成报告供后续分析
jsmm report --format json --output ci-memory-report.json
```

## 常见问题

### Q: 支持哪些 JavaScript 文件格式？

A: 目前支持 `.js`、`.mjs`、`.cjs`、`.jsx` 格式的文件。

### Q: 如何分析整个项目？

A: 可以指定项目目录路径，工具会递归分析所有 JavaScript 文件。

```bash
jsmm analyze --path ./src
```

### Q: 报告数据来自哪里？

A: 工具通过静态分析 JavaScript 代码的 AST（抽象语法树）来收集内存使用数据。

## 路线图

- [ ] 支持 TypeScript 文件分析
- [ ] 实现 JavaScript AST 解析
- [ ] 添加更多内存泄漏检测规则
- [ ] 支持配置文件（.jsmmrc）
- [ ] 集成更多报告格式（PDF、Markdown）
- [ ] 提供 VS Code 扩展
- [ ] 支持实时内存监控

## 贡献

欢迎提交 Issue 和 Pull Request！

## 许可证

MIT License

## 作者

Your Name

---

**注意：** 本工具目前处于开发阶段，部分功能仍在实现中。实际的内存分析功能需要集成 JavaScript 解析器（如 swc、babel-parser 等）。
