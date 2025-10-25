# Anki WebDAV Sync Server

一个用 Rust 实现的 Anki 同步服务器，作为中间层将 Anki 客户端的同步数据转发到 WebDAV 服务器。

## 功能特性

- ✅ 完整的 Anki 同步协议支持
- ✅ 集合(Collection)同步到 WebDAV
- ✅ 媒体文件同步到 WebDAV
- ✅ 本地缓存加速
- ✅ 多用户支持
- ✅ 基于 Token 的身份验证

## 架构

```
Anki客户端 <--同步协议--> Anki WebDAV服务器 <--WebDAV协议--> WebDAV服务器
                         (本项目)
```

## 快速开始

### 1. 配置文件

复制示例配置文件并修改：

```bash
cp config.example.toml config.toml
```

编辑 `config.toml`：

```toml
host = "0.0.0.0"
port = 27701
storage_path = "./data"

[webdav]
url = "http://your-webdav-server.com/webdav"
username = "your-username"
password = "your-password"
base_path = "/anki"

[[users]]
username = "ankiuser"
password = "ankipass"
```

### 2. 运行服务器

```bash
# 使用配置文件
CONFIG_PATH=config.toml cargo run --release

# 或使用环境变量
WEBDAV_URL=http://localhost:8080/webdav \
WEBDAV_USER=admin \
WEBDAV_PASS=password \
SYNC_USER=ankiuser \
SYNC_PASS=ankipass \
cargo run --release
```

### 3. 配置 Anki 客户端

在 Anki 中设置自定义同步服务器：

1. 打开 Anki
2. 工具 -> 首选项 -> 网络
3. 设置自定义同步服务器：
   - 同步URL: `http://your-server:27701/`
   - 媒体同步URL: `http://your-server:27701/`
4. 使用配置的用户名和密码登录

## 工作原理

1. **客户端同步**: Anki 客户端发起同步请求到本服务器
2. **数据接收**: 服务器接收集合和媒体数据，保存到本地缓存
3. **WebDAV上传**: 自动将数据上传到配置的 WebDAV 服务器
4. **数据下载**: 从 WebDAV 服务器拉取最新数据，提供给客户端

## 数据存储结构

### 本地存储
```
data/
├── username1/
│   ├── collection.anki2
│   └── media/
│       ├── file1.jpg
│       └── file2.mp3
└── username2/
    ├── collection.anki2
    └── media/
```

### WebDAV存储
```
/anki/
├── username1/
│   ├── collection.anki2
│   └── media/
│       ├── file1.jpg
│       └── file2.mp3
└── username2/
    ├── collection.anki2
    └── media/
```

## API 端点

### 认证
- `POST /hostkey` - 获取认证密钥

### 集合同步
- `POST /sync/meta` - 获取元数据
- `POST /sync/start` - 开始同步
- `POST /sync/applyGraves` - 应用删除
- `POST /sync/applyChanges` - 应用更改
- `POST /sync/chunk` - 获取数据块
- `POST /sync/applyChunk` - 应用数据块
- `POST /sync/sanityCheck2` - 完整性检查
- `POST /sync/finish` - 完成同步
- `POST /sync/abort` - 中止同步

### 完整同步
- `POST /sync/upload` - 上传完整集合
- `POST /sync/download` - 下载完整集合

### 媒体同步
- `GET /msync/begin` - 开始媒体同步
- `POST /msync/mediaChanges` - 媒体变更
- `POST /msync/upload/:filename` - 上传媒体文件
- `GET /msync/download/:filename` - 下载媒体文件

### 健康检查
- `GET /health` - 服务健康状态

## 环境变量

| 变量 | 说明 | 默认值 |
|------|------|--------|
| `CONFIG_PATH` | 配置文件路径 | - |
| `WEBDAV_URL` | WebDAV服务器URL | `http://localhost:8080/webdav` |
| `WEBDAV_USER` | WebDAV用户名 | `admin` |
| `WEBDAV_PASS` | WebDAV密码 | `password` |
| `SYNC_USER` | Anki同步用户名 | `ankiuser` |
| `SYNC_PASS` | Anki同步密码 | `ankipass` |
| `RUST_LOG` | 日志级别 | `anki_webdav_sync=info` |

## 依赖项

- **axum**: Web 框架
- **tokio**: 异步运行时
- **reqwest**: HTTP 客户端（用于 WebDAV）
- **serde**: 序列化/反序列化
- **tracing**: 日志记录

## 兼容性

- Anki 2.1.x
- 支持标准 WebDAV 协议的服务器（Nextcloud, ownCloud, 等）

## 安全建议

1. 使用 HTTPS 连接
2. 定期更改密码
3. 限制服务器访问IP
4. 启用 WebDAV 服务器的访问日志

## 故障排除

### 连接失败
- 检查服务器地址和端口
- 确认防火墙设置
- 查看服务器日志

### 同步失败
- 验证 WebDAV 凭据
- 检查 WebDAV 服务器可用性
- 查看详细日志: `RUST_LOG=debug`

### 媒体文件问题
- 确认 WebDAV 存储空间
- 检查文件权限
- 验证网络连接稳定性

## 开发

```bash
# 运行开发模式
cargo run

# 运行测试
cargo test

# 构建发布版本
cargo build --release
```

## 许可证

本项目参考 Anki 官方同步服务器实现，遵循 GNU AGPL v3 许可证。

## 致谢

- [Anki](https://github.com/ankitects/anki) - 官方 Anki 实现
- Anki 社区的贡献者们
