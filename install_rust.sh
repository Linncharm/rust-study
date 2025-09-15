#!/bin/bash

# Rust 安装脚本
# 这个脚本会帮助您安装Rust编程语言

echo "=== Rust 安装脚本 ==="
echo "正在检查Rust是否已安装..."

# 检查Rust是否已安装
if command -v rustc &> /dev/null; then
    echo "Rust 已经安装！"
    rustc --version
    cargo --version
    exit 0
fi

echo "Rust 未安装，开始安装..."

# 下载并运行rustup安装脚本
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y

# 添加Rust到PATH
source ~/.cargo/env

echo "Rust 安装完成！"
echo "请重新启动终端或运行以下命令来加载Rust环境："
echo "source ~/.cargo/env"

# 验证安装
if command -v rustc &> /dev/null; then
    echo "安装验证成功！"
    rustc --version
    cargo --version
else
    echo "安装可能失败，请手动运行："
    echo "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
fi
