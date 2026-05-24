# 使用 Render 原生 Rust 部署（更简单！）

## 为什么用这个方案
- ✅ 比 Docker 快 5-10 倍
- ✅ 更简单，不需要 Dockerfile
- ✅ Render 原生支持 Rust

## 部署配置

### 1. 在 Render 创建新的 Web Service
- **连接到**：https://github.com/slsgzs-cloud/guoguo-community
- **Name**：guoguo-community
- **Region**：选择最近的（如 Singapore）
- **Runtime**：Rust（选择这个！不是 Docker！）
- **Branch**：main
- **Root Directory**：（留空）
- **Build Command**：`cargo build --release --bin guoguo-web`
- **Start Command**：`./target/release/guoguo-web`
- **Instance Type**：Free（$0/月）
- **Auto-Deploy**：Yes

### 2. 环境变量（可选）
添加环境变量：
- `PORT` = `10000`（Render 会自动设置这个）

### 3. 点击 "Create Web Service"

## 预期部署时间
- 第一次：5-8 分钟
- 之后：1-2 分钟

## 验证部署成功
- 部署状态显示为 "Live"（绿色）
- 访问 https://guoguo-community.onrender.com
- 应该看到果果社区的主页！
