# Anki WebDAV 同步服务器架构文档

## 系统架构

### 整体架构图

```
┌─────────────────┐
│  Anki Desktop   │
│   (客户端)      │
└────────┬────────┘
         │ Anki同步协议
         │ (HTTP/HTTPS)
         ▼
┌─────────────────────────────────────────┐
│   Anki WebDAV Sync Server               │
│   ┌───────────────────────────────┐    │
│   │  HTTP Server (Axum)           │    │
│   │  - 认证处理                   │    │
│   │  - 路由分发                   │    │
│   └───────────┬───────────────────┘    │
│               │                         │
│   ┌───────────▼───────────────────┐    │
│   │  Sync Manager                 │    │
│   │  - 会话管理                   │    │
│   │  - 数据同步逻辑               │    │
│   └───────────┬───────────────────┘    │
│               │                         │
│   ┌───────────▼───────────────────┐    │
│   │  本地存储 (Local Cache)       │    │
│   │  - Collection.anki2           │    │
│   │  - Media Files                │    │
│   └───────────────────────────────┘    │
│               │                         │
└───────────────┼─────────────────────────┘
                │ WebDAV协议
                │ (HTTP/HTTPS)
                ▼
┌─────────────────────────────────────────┐
│   WebDAV Server                         │
│   (Nextcloud / 坚果云 / ownCloud)       │
│   ┌───────────────────────────────┐    │
│   │  /anki/                       │    │
│   │    ├── user1/                 │    │
│   │    │   ├── collection.anki2   │    │
│   │    │   └── media/              │    │
│   │    └── user2/                 │    │
│   │        ├── collection.anki2   │    │
│   │        └── media/              │    │
│   └───────────────────────────────┘    │
└─────────────────────────────────────────┘
```

## 数据流

### 同步流程

1. **客户端认证**
```
Anki客户端 → POST /hostkey → 服务器验证 → 返回 hkey
```

2. **集合同步**
```
客户端 → POST /sync/meta → 获取服务器状态
       → POST /sync/start → 开始同步
       → POST /sync/applyChanges → 应用更改
       → POST /sync/finish → 完成同步
                           ↓
                    保存到本地缓存
                           ↓
                    上传到 WebDAV
```

3. **媒体同步**
```
客户端 → GET /msync/begin → 获取媒体列表
       → POST /msync/upload/:filename → 上传文件
                                      ↓
                                保存到本地缓存
                                      ↓
                                上传到 WebDAV
```

### 数据存储策略

```
┌────────────────────┐
│   客户端请求       │
└─────────┬──────────┘
          │
          ▼
    ┌─────────┐
    │ 本地缓存 │ ◄── 快速访问
    └─────┬───┘
          │
          ▼
    ┌──────────┐
    │ WebDAV   │ ◄── 持久化存储
    └──────────┘
```

## 核心模块

### 1. main.rs
- 应用入口点
- 初始化日志
- 加载配置
- 启动 HTTP 服务器

### 2. config.rs
- 配置管理
- 支持 TOML 文件和环境变量
- 配置验证

### 3. auth.rs
- 用户认证
- hkey 生成
- Token 验证

### 4. handlers.rs
- HTTP 请求处理
- Anki 协议实现
- 路由定义

核心端点:
- `/hostkey` - 认证
- `/sync/*` - 集合同步
- `/msync/*` - 媒体同步
- `/health` - 健康检查

### 5. sync.rs
- 同步管理器
- 会话管理
- 本地缓存管理
- WebDAV 交互协调

### 6. webdav.rs
- WebDAV 客户端
- 文件上传/下载
- 目录管理
- 文件列表

## Anki 同步协议

### 认证流程
```
1. 客户端发送 username + password
2. 服务器生成 hkey = SHA1(username:password)
3. 后续请求使用 hkey 作为认证令牌
```

### 集合同步方法

| 方法 | 端点 | 说明 |
|------|------|------|
| HostKey | /hostkey | 获取认证密钥 |
| Meta | /sync/meta | 获取服务器元数据 |
| Start | /sync/start | 开始同步会话 |
| ApplyGraves | /sync/applyGraves | 应用删除操作 |
| ApplyChanges | /sync/applyChanges | 应用增量更改 |
| Chunk | /sync/chunk | 获取数据块 |
| ApplyChunk | /sync/applyChunk | 应用数据块 |
| SanityCheck2 | /sync/sanityCheck2 | 完整性检查 |
| Finish | /sync/finish | 完成同步 |
| Abort | /sync/abort | 中止同步 |
| Upload | /sync/upload | 上传完整集合 |
| Download | /sync/download | 下载完整集合 |

### 媒体同步方法

| 方法 | 端点 | 说明 |
|------|------|------|
| Begin | /msync/begin | 开始媒体同步 |
| MediaChanges | /msync/mediaChanges | 获取变更列表 |
| Upload | /msync/upload/:filename | 上传媒体文件 |
| Download | /msync/download/:filename | 下载媒体文件 |

## 技术栈

### 核心依赖

| 库 | 用途 | 版本 |
|----|------|------|
| axum | Web 框架 | 0.7 |
| tokio | 异步运行时 | 1.x |
| reqwest | HTTP 客户端 | 0.11 |
| serde | 序列化 | 1.0 |
| tracing | 日志 | 0.1 |

### 协议实现

- **HTTP**: Axum + Tower
- **WebDAV**: Reqwest (自定义方法: PROPFIND, MKCOL)
- **Anki Sync**: 基于 AnkiWeb 协议

## 性能考虑

### 缓存策略
1. **本地优先**: 先读本地缓存
2. **异步上传**: 后台上传到 WebDAV
3. **懒加载**: 按需从 WebDAV 下载

### 并发处理
- 使用 Tokio 异步运行时
- 每个用户独立会话
- 文件操作异步化

### 存储优化
- 增量同步减少数据传输
- 媒体文件去重
- 压缩传输

## 安全性

### 认证机制
```
Username + Password → SHA1 Hash → HKey
                                    ↓
                              后续请求认证
```

### 数据传输
- 支持 HTTPS
- WebDAV 基本认证
- Token 过期机制 (可扩展)

### 访问控制
- 用户隔离
- 路径验证
- 权限检查

## 扩展性

### 支持的扩展

1. **多存储后端**
   - 当前: WebDAV
   - 可扩展: S3, MinIO, 本地文件系统

2. **认证方式**
   - 当前: 基本认证
   - 可扩展: OAuth2, LDAP, JWT

3. **缓存策略**
   - 当前: 本地文件系统
   - 可扩展: Redis, Memcached

### 未来优化方向

- [ ] 数据库支持 (元数据管理)
- [ ] 集群部署支持
- [ ] 更细粒度的同步控制
- [ ] 版本控制和回滚
- [ ] 实时同步通知
- [ ] 同步冲突解决策略
- [ ] 性能监控和统计

## 错误处理

### 错误类型

```rust
pub enum AppError {
    Unauthorized(String),    // 401
    Internal(String),        // 500
}
```

### 错误处理流程

```
请求 → Handler → Result<Response, AppError>
                        ↓
                  IntoResponse
                        ↓
                  HTTP Response
```

## 日志系统

### 日志级别
- `ERROR`: 严重错误
- `WARN`: 警告信息
- `INFO`: 一般信息
- `DEBUG`: 调试信息
- `TRACE`: 详细跟踪

### 日志内容
- 请求信息 (方法, 路径)
- 认证状态
- 同步操作
- WebDAV 交互
- 错误详情

## 部署架构

### 单机部署
```
┌──────────────────┐
│   Anki Server    │
│   + WebDAV       │
│   (Docker)       │
└──────────────────┘
```

### 分布式部署
```
┌──────────────┐     ┌──────────────┐
│ Anki Server  │────▶│   WebDAV     │
│   (多实例)   │     │  (Nextcloud) │
└──────────────┘     └──────────────┘
      ▲
      │
┌─────┴──────┐
│  负载均衡  │
│  (Nginx)   │
└────────────┘
```

## 监控指标

### 关键指标
- 请求数量和速率
- 响应时间
- 错误率
- 存储使用量
- WebDAV 连接状态

### 健康检查
- `/health` 端点
- 返回 200 表示正常
- 可扩展: 检查 WebDAV 连接

## 开发指南

### 添加新端点

1. 在 `handlers.rs` 中添加处理函数
2. 在 `main.rs` 中注册路由
3. 更新文档

### 添加新存储后端

1. 创建新的客户端模块
2. 实现 Storage trait (如果定义)
3. 在 `sync.rs` 中集成

### 测试

```bash
# 单元测试
cargo test

# 集成测试
python test_server.py

# 手动测试
curl http://localhost:27701/health
```

## 参考资料

- [Anki 官方文档](https://docs.ankiweb.net/)
- [Anki 源码](https://github.com/ankitects/anki)
- [WebDAV 协议](https://datatracker.ietf.org/doc/html/rfc4918)
- [Axum 文档](https://docs.rs/axum/)
