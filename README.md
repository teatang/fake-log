# fake-log

一个在终端持续打印各种类型日志的命令行工具，让别人以为你在认真工作。

## 功能特性

- 支持多种日志类型：Nginx、pip、npm、Docker
- 随机生成逼真的日志输出
- 简单易用的命令行参数

## 安装

```bash
cargo build --release
```

或者直接运行：

```bash
cargo run
```

## 使用方法

```bash
# 显示帮助信息
fake-log -h

# 显示版本号
fake-log -V

# 显示可用的日志类型
fake-log -L

# 指定日志类型（默认 nginx）
fake-log -t nginx
fake-log -t pip
fake-log -t npm
fake-log -t docker
```

## 日志类型

| 类型 | 说明 |
|------|------|
| nginx | Nginx 访问日志 |
| pip | pip 安装日志 |
| npm | npm 安装日志 |
| docker | Docker 拉取镜像日志 |

## 示例输出

### Nginx 日志
```
192.168.1.45 - - [09/Mar/2026:14:32:15 +0800] "GET /api/users HTTP/1.1" 200 1234 "-" "Mozilla/5.0" 45
```

### pip 日志
```
Collecting numpy==1.24.0
Downloading numpy=1.24.0 (5000 kB)
Successfully installed numpy-1.24.0
```

### npm 日志
```
added 25 package(s) in 3s
audited 1250 packages in 15s
```

### Docker 日志
```
Pulling from library: nginx
Pulling image layer: 5
Downloading: 45 / 100 MB
Pull complete: 12 layers
```

## 开源协议

MIT License - 详见 [LICENSE](LICENSE) 文件
