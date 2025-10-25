# Anki WebDAV 同步服务器安装配置指南

## 目录
- [系统要求](#系统要求)
- [安装步骤](#安装步骤)
- [配置说明](#配置说明)
- [WebDAV服务器设置](#webdav服务器设置)
- [Anki客户端配置](#anki客户端配置)
- [常见问题](#常见问题)

## 系统要求

- Rust 1.70+ (如果从源码编译)
- 或者 Docker (使用容器部署)
- WebDAV 服务器 (Nextcloud, ownCloud, 或其他)
- 至少 100MB 磁盘空间

## 安装步骤

### 方式一: 从源码编译

1. **安装 Rust**
   ```bash
   # Linux/macOS
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   
   # Windows
   # 下载并运行 https://rustup.rs
   ```

2. **克隆或下载代码**
   ```bash
   cd /path/to/anki_server
   ```

3. **编译项目**
   ```bash
   cargo build --release
   ```

4. **运行服务器**
   ```bash
   ./target/release/anki_webdav_sync
   # 或 Windows
   .\target\release\anki_webdav_sync.exe
   ```

### 方式二: 使用 Docker

1. **使用 Docker Compose (推荐)**
   ```bash
   # 编辑 docker-compose.yml 修改配置
   docker-compose up -d
   ```

2. **单独使用 Docker**
   ```bash
   # 构建镜像
   docker build -t anki-webdav-sync .
   
   # 运行容器
   docker run -d \
     -p 27701:27701 \
     -e WEBDAV_URL=http://your-webdav-server/webdav \
     -e WEBDAV_USER=admin \
     -e WEBDAV_PASS=password \
     -e SYNC_USER=ankiuser \
     -e SYNC_PASS=ankipass \
     -v ./data:/app/data \
     anki-webdav-sync
   ```

## 配置说明

### 配置文件方式

创建 `config.toml`:

```toml
# 服务器监听地址
host = "0.0.0.0"

# 服务器端口
port = 27701

# 本地存储路径
storage_path = "./data"

# WebDAV 配置
[webdav]
# WebDAV 服务器地址
url = "https://your-cloud.com/remote.php/dav/files/username"

# WebDAV 用户名
username = "your-webdav-username"

# WebDAV 密码
password = "your-webdav-password"

# WebDAV 上的基础路径
base_path = "/anki"

# Anki 用户配置 (可以添加多个)
[[users]]
username = "user1"
password = "pass1"

[[users]]
username = "user2"
password = "pass2"
```

运行时指定配置文件:
```bash
CONFIG_PATH=config.toml ./anki_webdav_sync
```

### 环境变量方式

```bash
export WEBDAV_URL="https://your-cloud.com/remote.php/dav/files/username"
export WEBDAV_USER="your-webdav-username"
export WEBDAV_PASS="your-webdav-password"
export SYNC_USER="ankiuser"
export SYNC_PASS="ankipass"

./anki_webdav_sync
```

或使用提供的脚本:
```bash
# Linux/macOS
./run.sh

# Windows
run.bat
```

## WebDAV 服务器设置

### Nextcloud

1. **获取 WebDAV 地址**
   - 登录 Nextcloud
   - 左下角设置 -> 设置 -> 右侧底部
   - 复制 WebDAV 地址，格式类似:
     ```
     https://cloud.example.com/remote.php/dav/files/username/
     ```

2. **创建应用专用密码 (推荐)**
   - 设置 -> 安全 -> 应用专用密码
   - 创建新密码用于 Anki 同步

3. **配置示例**
   ```toml
   [webdav]
   url = "https://cloud.example.com/remote.php/dav/files/yourname"
   username = "yourname"
   password = "app-specific-password"
   base_path = "/anki"
   ```

### ownCloud

类似 Nextcloud:
```toml
[webdav]
url = "https://cloud.example.com/remote.php/webdav"
username = "yourname"
password = "your-password"
base_path = "/anki"
```

### 坚果云

```toml
[webdav]
url = "https://dav.jianguoyun.com/dav"
username = "your-email@example.com"
password = "app-password"  # 使用应用密码，不是登录密码
base_path = "/anki"
```

### 自建 WebDAV 服务器

如果你想使用本地 WebDAV 服务器进行测试:

```bash
# 使用 Docker 快速启动 WebDAV 服务器
docker run -d \
  -p 8080:80 \
  -e AUTH_TYPE=Basic \
  -e USERNAME=admin \
  -e PASSWORD=password \
  -v ./webdav-data:/var/lib/dav \
  bytemark/webdav
```

## Anki 客户端配置

### Anki Desktop (2.1.x)

1. **打开 Anki**

2. **设置自定义同步服务器**
   - 工具 -> 首选项
   - 点击 "网络" 标签
   - 勾选 "自定义同步服务器"
   - 同步服务器 URL: `http://your-server-ip:27701/`
   - 媒体同步服务器 URL: `http://your-server-ip:27701/`

3. **登录**
   - 点击 "同步" 按钮
   - 输入在服务器配置中设置的用户名和密码
   - 首次同步选择 "上传到服务器" 或 "从服务器下载"

### AnkiDroid (Android)

1. **打开 AnkiDroid**
2. **设置 -> 高级设置 -> 自定义同步服务器**
3. **同步 URL**: `http://your-server-ip:27701/`
4. **媒体同步 URL**: `http://your-server-ip:27701/`
5. **使用配置的用户名密码登录**

### AnkiMobile (iOS)

AnkiMobile 目前不支持自定义同步服务器。

## 安全建议

### 使用 HTTPS

1. **使用反向代理 (Nginx)**

   ```nginx
   server {
       listen 443 ssl;
       server_name anki.example.com;
       
       ssl_certificate /path/to/cert.pem;
       ssl_certificate_key /path/to/key.pem;
       
       location / {
           proxy_pass http://localhost:27701;
           proxy_set_header Host $host;
           proxy_set_header X-Real-IP $remote_addr;
           proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
           proxy_set_header X-Forwarded-Proto $scheme;
       }
   }
   ```

2. **Anki 客户端使用 HTTPS 地址**
   ```
   https://anki.example.com/
   ```

### 防火墙配置

只允许特定 IP 访问:
```bash
# iptables 示例
iptables -A INPUT -p tcp --dport 27701 -s 192.168.1.0/24 -j ACCEPT
iptables -A INPUT -p tcp --dport 27701 -j DROP
```

### 定期备份

备份 WebDAV 上的数据和本地缓存:
```bash
# 备份本地数据
tar -czf anki-backup-$(date +%Y%m%d).tar.gz ./data

# 备份 WebDAV (如果是本地)
tar -czf webdav-backup-$(date +%Y%m%d).tar.gz ./webdav-data
```

## 测试服务器

使用提供的测试脚本:
```bash
python test_server.py
```

或手动测试:
```bash
# 健康检查
curl http://localhost:27701/health

# 认证测试
curl -X POST http://localhost:27701/hostkey \
  -H "Content-Type: application/json" \
  -d '{"u":"ankiuser","p":"ankipass"}'
```

## 常见问题

### Q: 同步失败，提示连接错误
**A:** 检查:
1. 服务器是否运行: `curl http://localhost:27701/health`
2. 防火墙是否开放端口 27701
3. Anki 客户端配置的服务器地址是否正确

### Q: 认证失败
**A:** 
1. 确认用户名密码配置正确
2. 检查服务器日志
3. 确保密码没有特殊字符或正确转义

### Q: 媒体文件同步失败
**A:**
1. 检查 WebDAV 服务器存储空间
2. 确认 WebDAV 权限设置
3. 查看服务器日志中的详细错误信息

### Q: 如何查看日志
**A:** 
```bash
# 设置详细日志级别
RUST_LOG=debug ./anki_webdav_sync

# 或在 Docker 中
docker logs -f anki-sync-container
```

### Q: 能否多个设备同时同步
**A:** 可以。服务器支持多设备同步，但建议:
1. 一个设备同步完成后再使用另一个设备
2. 避免同时在多个设备上进行大量修改

### Q: WebDAV 连接超时
**A:**
1. 检查 WebDAV 服务器是否可访问
2. 测试 WebDAV 连接: 使用 WebDAV 客户端工具测试
3. 增加超时时间 (需要修改源码中的 timeout 值)

### Q: 数据存储在哪里
**A:**
- 本地缓存: `./data/username/`
- WebDAV: `/base_path/username/` (根据配置)

### Q: 如何迁移现有 Anki 数据
**A:**
1. 在一个设备上配置新的同步服务器
2. 首次同步选择 "上传到服务器"
3. 在其他设备上选择 "从服务器下载"

## 监控和维护

### 日志级别
```bash
# 仅显示重要信息
RUST_LOG=info

# 显示调试信息
RUST_LOG=debug

# 显示所有信息
RUST_LOG=trace
```

### 磁盘空间监控
```bash
# 检查数据目录大小
du -sh ./data

# 检查 WebDAV 存储
# (根据你的 WebDAV 服务器而定)
```

### 性能优化
- 定期清理旧的媒体文件
- 监控 WebDAV 服务器性能
- 考虑使用 SSD 存储
- 配置适当的网络带宽

## 升级

### 从源码升级
```bash
git pull
cargo build --release
# 重启服务
```

### Docker 升级
```bash
docker-compose pull
docker-compose up -d
```

## 支持和反馈

遇到问题或有建议，请:
- 查看日志文件
- 检查配置是否正确
- 参考 Anki 官方文档
- 提交 Issue (如果是开源项目)

---

**祝你使用愉快! 🎉**
