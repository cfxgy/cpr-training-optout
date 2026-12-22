<div align="center">

# CPR Training Opt-out

**在 Codex Proxy RS 中批量提交 ChatGPT 训练退出请求，逐个核对账号回执。**

[![Release](https://img.shields.io/github/v/release/cfxgy/cpr-training-optout?color=167759&label=Release)](https://github.com/cfxgy/cpr-training-optout/releases/latest)
[![Build and publish](https://github.com/cfxgy/cpr-training-optout/actions/workflows/release.yml/badge.svg?branch=v0.2.3)](https://github.com/cfxgy/cpr-training-optout/actions/workflows/release.yml)
[![CPR 3.63–3.68 RC](https://img.shields.io/badge/CPR-3.63_to_3.68_RC-2563eb)](plugin.json)
[![Linux x86_64](https://img.shields.io/badge/Linux-x86__64-475569)](https://github.com/cfxgy/cpr-training-optout/releases/tag/v0.2.3)

[下载安装包](https://github.com/cfxgy/cpr-training-optout/releases/latest) · [快速开始](#快速开始) · [回执说明](#回执说明) · [权限与数据](#权限与数据) · [报告问题](https://github.com/cfxgy/cpr-training-optout/issues)

[![License MITNC-1.0](https://img.shields.io/badge/License-MITNC--1.0-475569)](LICENSE)

</div>

管理多个 ChatGPT 账号时，你可以在 CPR 管理页勾选账号，核对名称和 ID 后，统一请求关闭「为所有人改进模型」。插件按顺序提交，并为每个账号保留最近一次回执，方便下次打开时找出需要跟进的账号。

- **手动触发**　打开页面、刷新列表和更新账号凭据都不会触发提交。
- **逐个检查**　提交前重新核对账号类型、启用状态和凭据版本。单个账号失败后，队列继续处理其他账号。
- **按需重试**　没有定时任务或自动重试。可以只勾选需要再次处理的账号。

> [!IMPORTANT]
> **「提交成功」表示上游接受了请求。** 插件无法实时读取训练开关。请在对应账号的 **ChatGPT → 设置 → 数据控制 → 为所有人改进模型** 中核实最终状态。插件不会更改 Codex 环境设置。

## 快速开始

### 1. 确认兼容性

| 项目 | v0.2.3 要求 |
| --- | --- |
| CPR 宿主 | 正式版 **3.63.0 至 3.67.0**，候选版 **3.68.0-rc.1 至 rc.4** |
| 运行平台 | Linux x86_64，指运行 CPR 的服务器 |
| 账号 | 已启用的 OpenAI OAuth 账号 |
| 插件标识 | `cfxgy.training-optout` |

[兼容性测试](.github/workflows/release.yml) 使用各版本 SDK 校验同一个安装包，并运行模拟宿主测试。未逐一部署真实 CPR 实例。3.68.0 正式版及后续版本尚未纳入范围。

### 2. 下载并校验

从 [v0.2.3 发布页](https://github.com/cfxgy/cpr-training-optout/releases/tag/v0.2.3) 的 **Assets** 下载以下两个文件，放在同一目录。GitHub 自动生成的 **Source code** 压缩包不能直接安装。

| 文件 | 用途 |
| --- | --- |
| [插件安装包 · .tar.gz](https://github.com/cfxgy/cpr-training-optout/releases/download/v0.2.3/cfxgy.training-optout-0.2.3-x86_64-unknown-linux-gnu.tar.gz) | 原样上传到 CPR，无需解压 |
| [SHA-256 校验文件](https://github.com/cfxgy/cpr-training-optout/releases/download/v0.2.3/cfxgy.training-optout-0.2.3-x86_64-unknown-linux-gnu.tar.gz.sha256) | 检查安装包是否完整 |

在 Linux 下载目录执行以下命令，确认输出为 `OK` 后再安装。

```bash
sha256sum -c cfxgy.training-optout-0.2.3-x86_64-unknown-linux-gnu.tar.gz.sha256
```

<details>
<summary>在 Windows 上使用 PowerShell 校验</summary>

```powershell
$file = 'cfxgy.training-optout-0.2.3-x86_64-unknown-linux-gnu.tar.gz'
$expected = ((Get-Content "$file.sha256" -Raw) -split '\s+')[0]
if ((Get-FileHash $file -Algorithm SHA256).Hash -ne $expected) {
    throw '校验失败，请重新下载安装包和校验文件'
}
'OK'
```

</details>

### 3. 首次提交

1. 打开 **CPR → 插件管理**，上传安装包，核对插件标识后启用。
2. 进入 **训练数据退出**，先勾选一个可以登录 ChatGPT 核实的账号。
3. 点击 **关闭训练分享**，核对账号 ID 和选中数量，再点击 **确认提交 1 个账号**。
4. 查看该行回执，并在 [ChatGPT 数据控制](https://help.openai.com/zh-hans-cn/articles/7730893-data-controls-in-chatgpt) 中核实开关。确认符合预期后再批量处理。

批量提交期间请保持页面打开。关闭页面可能中断后续请求。重新提交会再次发送请求，包括之前已经成功的账号。

## 回执说明

| 页面标签 | 含义 | 建议操作 |
| --- | --- | --- |
| 🟢 提交成功 | HTTP 204 且正文为空，或 HTTP 200 且 JSON 符合成功判定 | 在 ChatGPT 核实开关 |
| 🔴 提交失败 | 收到 HTTP 4xx 或 5xx | 查看状态码，检查账号授权和代理出口 |
| 🟡 结果未确认 | 网络异常、响应无法识别或提交时账号信息变化 | 先核实开关，再决定是否重试 |
| 🟡 未提交 | 凭据不可用或即将到期 | 等待 CPR 刷新凭据后重新选择 |
| ⚪ 暂无记录 | 当前插件实例没有该账号的回执 | 无法据此判断训练开关是否开启 |

**凭据已更新** 表示上次提交使用了旧版本凭据。**记录未保存** 表示此次回执没有写入 CPR，刷新后可能看到更早的记录。

## 权限与数据

该插件以 `trustedProcess` 模式运行，具备读取账号凭据的权限。安装前请确认信任插件来源，并将操作权限限制在获授权的管理员范围内。

| 操作 | 读取或发送的数据 |
| --- | --- |
| 打开或刷新列表 | 从 CPR 读取账号信息和最近回执，不向 ChatGPT 提交请求 |
| 确认提交 | 读取所选账号的访问令牌，通过 CPR 的账号 HTTP 服务向 `chatgpt.com` 发送设置请求 |
| 保存回执 | 在 CPR 私有状态中以账号 ID 为键，记录时间、凭据版本、HTTP 状态和接受标记 |

插件不将令牌或上游响应正文写入回执。未绑定账号代理时，CPR 可能使用宿主默认出口。上游设置接口未公开，接口变化可能影响提交或结果判断。

## 常见问题

<details>
<summary>为什么账号没有出现在列表里？</summary>

确认账号在 CPR 中已启用，提供方为 OpenAI，认证方式为 OAuth。API Key 账号不会显示。

</details>

<details>
<summary>为什么换了插件实例后显示「暂无记录」？</summary>

回执保存在当前插件实例的私有状态中。其他系统或实例的历史记录不会自动导入。已有账号的开关状态请到 ChatGPT 核实。

</details>

<details>
<summary>返回 HTTP 200，为什么仍显示「结果未确认」？</summary>

插件还会检查响应正文。如果上游返回 HTML、缺少明确的成功字段，或正文无法完整读取，插件会保留未确认状态。具体规则见 [Rust 响应判定代码](src/lib.rs)。

</details>

## 从源码构建

在 Linux x86_64 上准备 Git、Rustup 和 Python 3。仓库通过 [rust-toolchain.toml](rust-toolchain.toml) 固定 Rust 1.99.1，SDK 和打包工具使用同一 CPR 提交。

```bash
git clone https://github.com/cfxgy/cpr-training-optout.git
cd cpr-training-optout
cargo test
cargo build
python3 smoke.py
```

[模拟宿主测试](smoke.py) 使用虚构凭据，覆盖账号筛选、二次确认、凭据版本变化、请求发送和回执读取。测试不连接真实账号，也无法验证真实开关是否生效。

<details>
<summary>使用官方 CPR CLI 生成 Linux 安装包</summary>

```bash
cargo install --locked --git https://github.com/zyycn/codex-proxy-rs.git \
  --rev 886aff35b546ec9e4a405ce9611882ebeb0b2c40 codex-proxy-plugin-cli

cpr-plugin package \
  --manifest plugin.json \
  --binary target/debug/training-optout \
  --target x86_64-unknown-linux-gnu \
  --output-dir out

(cd out && sha256sum -c *.sha256)
```

完整流程见 [GitHub Actions 发布配置](.github/workflows/release.yml)。

</details>

## 参与贡献

欢迎通过 [Issues](https://github.com/cfxgy/cpr-training-optout/issues) 报告问题，或提交 Pull Request。报告问题时请提供 CPR 版本、插件版本、复现步骤、页面标签和 HTTP 状态码。

**请先脱敏。** 不要公开令牌、API Key、Cookie、账号 ID、邮箱、代理地址或未经处理的日志与截图。

## 许可证

自 v0.2.2 起，项目采用 [MIT + NO CLAUDE（MITNC-1.0）](LICENSE)。该许可对 Anthropic 及条款所列关联方和用途设有限制，允许其他使用者在许可条件下商用、修改和再分发。完整条款以 LICENSE 为准。

已发布的 [v0.2.1](https://github.com/cfxgy/cpr-training-optout/releases/tag/v0.2.1) 保留原 MIT 许可声明。第三方依赖仍适用各自的许可证。
