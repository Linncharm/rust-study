# Rust 学习项目 - 快速开始指南

## 第一步：安装Rust

如果您的系统上还没有安装Rust，请运行以下命令：

```bash
# 运行安装脚本
./install_rust.sh

# 或者手动安装
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
```

## 第二步：验证安装

```bash
# 检查Rust版本
rustc --version

# 检查Cargo版本
cargo --version
```

## 第三步：运行示例

### 运行主程序（基础语法）
```bash
cargo run
```

### 运行特定示例
```bash
# 所有权和借用
cargo run --example ownership_borrowing

# 结构体和枚举
cargo run --example structs_enums

# 错误处理
cargo run --example error_handling

# 集合和迭代器
cargo run --example collections_iterators

# 模块和包管理
cargo run --example modules_packages
```

## 第四步：运行测试

```bash
# 运行所有测试
cargo test

# 运行特定模块的测试
cargo test math
cargo test utils
cargo test config
```

## 第五步：构建项目

```bash
# 构建项目
cargo build

# 构建发布版本
cargo build --release
```

## 学习建议

1. **从基础开始**：先运行 `cargo run` 查看基础语法示例
2. **按顺序学习**：按照示例的顺序逐步学习各个概念
3. **动手实践**：修改代码并观察结果
4. **阅读注释**：每个示例都有详细的中文注释
5. **运行测试**：确保理解每个概念的正确用法

## 常见问题

### Q: 编译错误怎么办？
A: 仔细阅读错误信息，Rust的编译器会给出详细的错误提示和修复建议。

### Q: 如何修改代码？
A: 可以直接编辑 `src/main.rs` 或 `examples/` 目录下的文件，然后重新运行。

### Q: 如何添加新的示例？
A: 在 `examples/` 目录下创建新的 `.rs` 文件，并在 `Cargo.toml` 中添加相应的配置。

## 下一步

完成基础学习后，您可以：
- 阅读 [Rust官方文档](https://doc.rust-lang.org/)
- 学习 [Rust编程语言书籍](https://doc.rust-lang.org/book/)
- 参与 [Rust社区](https://www.rust-lang.org/community)
- 创建自己的Rust项目

祝您学习愉快！🚀
