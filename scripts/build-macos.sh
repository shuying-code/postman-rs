#!/usr/bin/env bash
# Build macOS binaries (Apple Silicon + Intel -> Universal). MUST run on macOS.（中文说明：构建、运行）
set -euo pipefail # 设置 Shell 运行选项
cd "$(dirname "$0")/.." # 切换工作目录

NAME=pmrs # 变量赋值 NAME
mkdir -p dist # 创建目录

echo ">> adding targets" # 输出日志信息
rustup target add aarch64-apple-darwin x86_64-apple-darwin # 执行命令

echo ">> building arm64" # 输出日志信息
cargo build --release --target aarch64-apple-darwin # 执行 Cargo 构建命令
echo ">> building x86_64" # 输出日志信息
cargo build --release --target x86_64-apple-darwin # 执行 Cargo 构建命令

echo ">> creating universal binary" # 输出日志信息
lipo -create \
  -output "dist/${NAME}-macos-universal" \
  "target/aarch64-apple-darwin/release/${NAME}" \
  "target/x86_64-apple-darwin/release/${NAME}" # 执行命令
chmod +x "dist/${NAME}-macos-universal" # 修改文件权限

# Ad-hoc sign so Gatekeeper is less grumpy on the build machine (harmless if skipped).（中文说明：构建）
codesign --force --sign - "dist/${NAME}-macos-universal" 2>/dev/null || true # 执行命令

echo ">> creating universal GUI binary" # 输出日志信息
lipo -create \
  -output "dist/${NAME}-gui-macos-universal" \
  "target/aarch64-apple-darwin/release/${NAME}-gui" \
  "target/x86_64-apple-darwin/release/${NAME}-gui" # 执行命令
chmod +x "dist/${NAME}-gui-macos-universal" # 修改文件权限
codesign --force --sign - "dist/${NAME}-gui-macos-universal" 2>/dev/null || true # 执行命令

echo ">> done: dist/${NAME}-macos-universal and dist/${NAME}-gui-macos-universal" # 输出日志信息
lipo -info "dist/${NAME}-macos-universal" # 执行命令
lipo -info "dist/${NAME}-gui-macos-universal" # 执行命令
