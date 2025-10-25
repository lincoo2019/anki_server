# Anki WebDAV 同步服务器 - 快速入门

## 5分钟快速部署

### 前置条件
- 已安装 Rust (或使用 Docker)
- 有一个 WebDAV 服务器 (Nextcloud/坚果云/ownCloud 等)

### 步骤 1: 下载或克隆代码

```bash
cd I:\prototype\anki_server
```

### 步骤 2: 配置

编辑 `config.example.toml` 并保存为 `config.toml`:

```toml
host = "0.0.0.0"
port = 27701
storage_path = "./data"

[webdav]
# 修改为你的 WebDAV 服务器地址
url = "https://your-cloud.com/remote.php/dav/files/username"
username = "your-webdav-username"
password = "your-webdav-password"
base_path = "/anki"

[[users]]
# 修改为你想要的 Anki 同步用户名和密码
username = "ankiuser"
password = "ankipass"
```

### 步骤 3: 运行服务器

**方式一: 使用 Cargo**
```bash
cargo run --release
```

**方式二: 使用环境变量 (Windows)**
```batch
set WEBDAV_URL=https://your-cloud.com/remote.php/dav/files/username
set WEBDAV_USER=your-webdav-username
set WEBDAV_PASS=your-webdav-password
set SYNC_USER=ankiuser
set SYNC_PASS=ankipass
cargo run --release
```

**方式三: 使用 Docker Compose**
```bash
# 编辑 docker-compose.yml 中的环境变量
docker-compose up -d
```

### 步骤 4: 测试服务器

```bash
# 检查服务器是否运行
curl http://localhost:27701/health

# 或使用测试脚本
python test_server.py
```

### 步骤 5: 配置 Anki 客户端

1. 打开 Anki
2. 工具 -> 首选项 -> 网络
3. 勾选 "自定义同步服务器"
4. 填写:
   - 同步服务器 URL: `http://localhost:27701/`
   - 媒体同步服务器 URL: `http://localhost:27701/`
5. 点击同步，输入用户名 `ankiuser` 和密码 `ankipass`

### 步骤 6: 首次同步

- 如果这是首次使用，选择 "上传到服务器"
- 如果要从服务器恢复，选择 "从服务器下载"

## 常用 WebDAV 配置示例

### Nextcloud
```toml
[webdav]
url = "https://cloud.example.com/remote.php/dav/files/yourname"
username = "yourname"
password = "app-password"  # 创建应用专用密码
base_path = "/anki"
```

### 坚果云
```toml
[webdav]
url = "https://dav.jianguoyun.com/dav"
username = "your-email@example.com"
password = "app-password"  # 使用应用密码
base_path = "/anki"
```

### ownCloud
```toml
[webdav]
url = "https://cloud.example.com/remote.php/webdav"
username = "yourname"
password = "your-password"
base_path = "/anki"
```

## 故障排除

### 问题: 服务器无法启动
```bash
# 检查端口是否被占用
netstat -ano | findstr :27701  # Windows
lsof -i :27701                 # Linux/macOS

# 更改端口
set PORT=8080  # 或在 config.toml 中修改
```

### 问题: WebDAV 连接失败
```bash
# 测试 WebDAV 连接
curl -X PROPFIND "https://your-webdav-url" \
  -u username:password \
  --header "Depth: 1"
```

### 问题: 查看日志
```bash
# 启用详细日志
set RUST_LOG=debug
cargo run --release
```

## 下一步

- 阅读 [完整文档](README.md)
- 查看 [详细配置指南](SETUP.md)
- 设置 HTTPS (生产环境推荐)
- 配置自动启动服务

## 常见命令

```bash
# 编译发布版本
cargo build --release

# 运行测试
python test_server.py

# 查看帮助
cargo run -- --help

# Docker 构建
docker build -t anki-webdav-sync .

# Docker 运行
docker run -p 27701:27701 anki-webdav-sync
```

## 生产环境部署建议

1. **使用反向代理 (Nginx/Caddy)**
2. **启用 HTTPS**
3. **配置防火墙规则**
4. **设置系统服务自动启动**
5. **定期备份数据**

详细步骤请参考 [SETUP.md](SETUP.md)

---

🎉 开始享受你的私有 Anki 同步服务吧！
