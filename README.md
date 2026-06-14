# PopRaKo W

现代协同漫画翻校与管理平台。

## 默认后端

当前默认迁移目标为 `backend-v3-rust`：

```bash
cd backend-v3-rust
cp .env.sample .env
cargo run -p poprako-migration
cargo run -p poprako-api
```

## 维护说明

- `backend-v3-rust`：Rust MVC 后端，使用 Salvo、SeaORM、Redis 与 SignalR JSON Hub 协议子集。
- `backend-v2-dotnet`：历史 .NET 兼容实现，保留用于迁移对照。
- `backend-v1`：历史 Go 实现，保留用于接口与数据模型参考。
