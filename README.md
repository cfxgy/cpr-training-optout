# CPR 训练数据退出插件

在 Codex Proxy RS 管理页选择已启用的 OpenAI OAuth 账号，手动提交关闭 ChatGPT「为所有人改进模型」的请求。支持多选和逐账号查看上次提交结果。没有定时任务或自动重试。

## 安装

v0.2.1 适配 **CPR 3.67.0 / Linux x86_64**。从 [Releases](https://github.com/cfxgy/cpr-training-optout/releases) 下载同一版本的安装包和校验文件，在下载目录运行

    sha256sum -c cfxgy.training-optout-0.2.1-x86_64-unknown-linux-gnu.tar.gz.sha256

在 CPR 插件管理中上传安装包并启用。打开「训练数据退出」，建议先选一个账号，核对账号名称和 ID 后点击「关闭训练分享」，再次点击确认。

## 如何理解结果

| 标签 | 含义 |
| --- | --- |
| 提交成功 | 收到空的 HTTP 204，或 HTTP 200 且 JSON 中有明确的成功标志 |
| 提交失败 | 上游返回 HTTP 4xx 或 5xx |
| 结果未确认 | 网络异常、响应格式不明或其他无法确认的结果 |
| 暂无记录 | 当前插件没有该账号的提交记录 |

**提交成功只表示请求获得成功回执。** 刷新列表只读取账号和历史记录。实际开关请在 [ChatGPT 数据控制](https://help.openai.com/zh-hans-cn/articles/7730893-data-controls-in-chatgpt) 中核实。插件不修改 Codex 环境设置。

## 权限与限制

- 插件以 trustedProcess 模式运行，有读取账号凭据的权限。仅向可信管理员开放。提交时通过宿主的账号 HTTP 服务访问 chatgpt.com 的非公开设置接口，该接口可能变化。未配置账号代理时可能使用宿主默认出口。
- 私有状态以账号 ID 为键，保存最近一次请求的时间、凭据版本、HTTP 状态和接受标记。插件不保存令牌或上游响应正文。若保存失败，刷新后可能仍显示之前的记录。
- 批量操作按顺序发送，关闭页面可能中断后续操作。再次提交会重新发送请求。
- 当前版本已通过模拟宿主测试，未独立验证真实账号开关。

## 开发与打包

使用 Rust 1.99.1 和 [CPR 插件 CLI](https://github.com/zyycn/codex-proxy-rs/tree/886aff35b546ec9e4a405ce9611882ebeb0b2c40/backend/apps/plugin-cli)。在 Linux x86_64 上执行

    cargo test
    cargo build
    python3 smoke.py
    cpr-plugin package --manifest plugin.json --binary target/debug/training-optout --target x86_64-unknown-linux-gnu --output-dir out

模拟测试使用虚构凭据，不请求真实账号。发布流程从源码构建，使用固定提交的 SDK 和 CLI。
