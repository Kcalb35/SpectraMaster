# SpectraMaster

《高等有机化学——波谱分析》课程配套习题库，基于 Rust + React + SQLite 的单进程低内存重构版。

## 构建镜像

```bash
docker build -t spectra-master:latest .
```

## 部署

### `docker-compose.yml` 示例

```yaml
services:
  spectra-master:
    image: spectra-master:latest
    container_name: spectra-master
    ports:
      - "0.0.0.0:3000:3000"
    volumes:
      - ./data:/data
    environment:
      ADMIN_USERNAME: admin
      ADMIN_PASSWORD: change-me-strong-password
      JWT_SECRET: change-me-to-a-random-string-at-least-32-chars
    restart: unless-stopped
```

启动与停止：

```bash
# 启动（首次会自动创建 ./data/spectra.sqlite 与 ./data/images）
docker compose up -d

# 查看日志
docker logs -f spectra-master

# 停止并移除容器（数据保留在 ./data）
docker compose down
```

> 使用仓库自带的 [docker-compose.yml](docker-compose.yml) 时，可先 `cp .env.example .env` 修改配置后执行 `docker compose up -d`。

## 从旧版备份迁移数据

```bash
docker run --rm \
  -v /path/to/spectra-backup:/legacy:ro \
  -v "$(pwd)/data:/data" \
  spectra-master:latest migrate \
  --legacy-db /legacy/spectra.sqlite \
  --legacy-images /legacy/images \
  --data-dir /data
```
