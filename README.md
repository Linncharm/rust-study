# Rust 学习项目

这是一个完整的Rust学习项目，通过实际的代码示例帮助您快速入门Rust编程语言。

## 项目结构

```
rust-study/
├── Cargo.toml              # 项目配置文件
├── README.md               # 项目说明文档
├── src/                    # 源代码目录
│   ├── main.rs            # 主程序入口（基础语法示例）
│   ├── lib.rs             # 库文件入口
│   ├── math.rs            # 数学模块
│   ├── utils.rs           # 工具模块
│   └── config.rs          # 配置模块
└── examples/              # 示例程序目录
    ├── ownership_borrowing.rs    # 所有权和借用示例
    ├── structs_enums.rs          # 结构体和枚举示例
    ├── error_handling.rs         # 错误处理示例
    ├── collections_iterators.rs  # 集合和迭代器示例
    └── modules_packages.rs       # 模块和包管理示例
```

## 学习内容

### 1. 基础语法 (`src/main.rs`)
- 变量和可变性
- 数据类型（整数、浮点数、布尔值、字符、元组、数组）
- 函数定义和调用
- 控制流（if、loop、while、for）
- 字符串处理

### 2. 所有权和借用 (`examples/ownership_borrowing.rs`)
- 所有权规则
- 移动（Move）和克隆（Clone）
- 引用和借用
- 切片类型
- 生命周期基础

### 3. 结构体和枚举 (`examples/structs_enums.rs`)
- 结构体定义和使用
- 方法语法
- 枚举定义和使用
- Option 枚举
- match 控制流
- if let 简洁控制流

### 4. 错误处理 (`examples/error_handling.rs`)
- panic! 宏
- Result 枚举
- 错误传播
- 自定义错误类型
- 错误处理最佳实践

### 5. 集合和迭代器 (`examples/collections_iterators.rs`)
- 向量（Vec）
- 字符串
- 哈希映射（HashMap）
- 哈希集合（HashSet）
- 迭代器基础
- 迭代器适配器
- 迭代器消费者
- 自定义迭代器

### 6. 模块和包管理 (`examples/modules_packages.rs`)
- 模块系统
- 包管理
- 配置管理
- 异步编程
- JSON 处理
- 错误处理

## 如何运行

### 前置要求

确保您的系统已安装Rust。如果尚未安装，请访问 [rustup.rs](https://rustup.rs/) 进行安装。

### 运行主程序

```bash
# 运行基础语法示例
cargo run

# 运行特定示例
cargo run --example ownership_borrowing
cargo run --example structs_enums
cargo run --example error_handling
cargo run --example collections_iterators
cargo run --example modules_packages
```

### 运行测试

```bash
# 运行所有测试
cargo test

# 运行特定模块的测试
cargo test math
cargo test utils
cargo test config
```

### 构建项目

```bash
# 构建项目
cargo build

# 构建发布版本
cargo build --release
```

## 学习建议

### 1. 按顺序学习
建议按照以下顺序学习各个示例：
1. 基础语法 (`src/main.rs`)
2. 所有权和借用
3. 结构体和枚举
4. 错误处理
5. 集合和迭代器
6. 模块和包管理

### 2. 动手实践
- 运行每个示例程序
- 修改代码并观察结果
- 尝试解决练习题
- 创建自己的小项目

### 3. 深入理解
- 阅读Rust官方文档
- 学习Rust编程语言书籍
- 参与Rust社区讨论
- 查看其他开源Rust项目

## 项目特色

### 1. 完整的示例
每个概念都有详细的代码示例，包含注释和说明。

### 2. 实际应用
示例不仅展示语法，还包含实际应用场景。

### 3. 测试覆盖
所有模块都包含单元测试，确保代码的正确性。

### 4. 最佳实践
代码遵循Rust的最佳实践和惯用法。

## 依赖项

项目使用以下主要依赖：

- `serde` - 序列化和反序列化
- `serde_json` - JSON处理
- `tokio` - 异步运行时
- `reqwest` - HTTP客户端

## 贡献

欢迎提交Issue和Pull Request来改进这个学习项目！

## 许可证

本项目采用MIT许可证。详情请查看LICENSE文件。

## 相关资源

- [Rust官方文档](https://doc.rust-lang.org/)
- [Rust编程语言书籍](https://doc.rust-lang.org/book/)
- [Rust标准库文档](https://doc.rust-lang.org/std/)
- [Cargo文档](https://doc.rust-lang.org/cargo/)
- [Rust社区](https://www.rust-lang.org/community)

## 更新日志

### v1.0.0 (2024-01-01)
- 初始版本
- 包含基础语法、所有权、结构体、错误处理、集合、模块等示例
- 完整的测试覆盖
- 详细的文档说明

---

开始您的Rust学习之旅吧！🚀
