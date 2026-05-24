# 使用 Rust 官方镜像作为构建阶段
FROM rust:1.75 as builder

# 安装必要的依赖
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# 设置工作目录
WORKDIR /app

# 复制源代码
COPY . .

# 构建发布版本（优化构建）
RUN cargo build --release --bin guoguo-web

# 运行阶段 - 使用更小的镜像
FROM debian:bookworm-slim

# 安装运行时依赖
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

# 从构建阶段复制二进制文件
COPY --from=builder /app/target/release/guoguo-web /usr/local/bin/

# 复制前端文件
COPY --from=builder /app/web /app/web

# 设置环境变量
ENV PORT=10000
ENV RUST_LOG=info

# 暴露端口
EXPOSE 10000

# 健康检查
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD curl -f http://localhost:10000/ || exit 1

# 启动命令
CMD ["guoguo-web"]
