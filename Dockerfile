# 使用更新的 Rust 版本（支持 lock file v4）
FROM rust:1.80 as builder

# 安装必要的依赖
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# 设置工作目录
WORKDIR /app

# 复制 Cargo 文件（用于缓存依赖）
COPY Cargo.toml Cargo.lock ./
COPY crates/guoguo-core/Cargo.toml ./crates/guoguo-core/
COPY crates/guoguo-social/Cargo.toml ./crates/guoguo-social/
COPY crates/guoguo-web/Cargo.toml ./crates/guoguo-web/

# 创建空源文件以构建依赖
RUN mkdir -p ./crates/guoguo-core/src && \
    echo "// placeholder" > ./crates/guoguo-core/src/lib.rs && \
    mkdir -p ./crates/guoguo-social/src && \
    echo "// placeholder" > ./crates/guoguo-social/src/lib.rs && \
    mkdir -p ./crates/guoguo-web/src && \
    echo "fn main() {}" > ./crates/guoguo-web/src/main.rs

# 构建依赖（缓存层）
RUN cargo build --release --bin guoguo-web

# 复制真实的源代码
COPY crates ./crates/

# 重新构建
RUN touch ./crates/guoguo-web/src/main.rs && cargo build --release --bin guoguo-web

# 运行阶段 - 使用更小的镜像
FROM debian:bookworm-slim

# 安装运行时依赖
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

# 从构建阶段复制二进制文件
COPY --from=builder /app/target/release/guoguo-web /usr/local/bin/

# 设置环境变量
ENV PORT=10000
ENV RUST_LOG=info

# 暴露端口
EXPOSE 10000

# 启动命令
CMD ["guoguo-web"]
