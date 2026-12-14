# Cascade 功能基线清单（每次出包前必查）

> 用途：防止"出新版本反而少功能"。以 v5.3 完整产品线（tag `v5.3` / 分支 `sprint1-b1`）为基线，
> 出包前跑核对脚本，任何 COUNT=0 必须写明原因并经确认，否则不出包。

## 核对命令

```bash
cd /opt/cascade/agent-repo/repo
bash scripts/check_features.sh <要出包的 ref>
```

脚本位置：`scripts/check_features.sh`。

## 功能清单

| # | 功能 | 标志符号 | 检查路径 | v5.3 | v5.5 |
|---|------|---------|---------|------|------|
| 1 | 视频抓取-桌面 UI（输入框+按钮） | `grab_video` | crates/downloads/src/pages/new_download.rs | ✅ | ❌ 0 |
| 2 | 视频抓取-agent 端点 | `api/v1/grab` | native/agent/src/gateway.rs | ✅ | ❌ 0 |
| 3 | 视频抓取-web 卡片 | `VideoGrabCard` | web/src | ✅ | ❌ 0 |
| 4 | 视频抓取-CLI | `fn grab` | native/cli/src | ✅ | ❌ 0 |
| 5 | 新建下载页 | `new_download` | crates/downloads/src/pages | ✅ | ✅ 8 |
| 6 | 线程数控制 | `effective_thread_limit` | crates/downloads/src | ✅ | ✅ 1 |
| 7 | 下载分组 | `group_panel` | crates/downloads/src | ✅ | ✅ 7 |
| 8 | 任务队列 | `queue_manager` | crates/downloads/src | ✅ | ✅ 11 |
| 9 | 代理设置 | `manual_proxy_url` | crates | ✅ | ✅ 15 |
| 10 | UA 规则 | `site_user_agent_rules` | crates/settings/src | ✅ | ✅ 7 |
| 11 | 插件市场 | `market` | crates/extensions/src/market.rs | ✅ | ✅ |
| 12 | 受管组件 ffmpeg/yt-dlp | `ComponentKind` | crates/extensions/src/pages/managed_components.rs | ✅ | ✅ 36 |
| 13 | 云同步-agent | `sync` | native/agent/src/cloud | ✅ | ✅ 232 |
| 14 | 云同步 403 面板 | `SyncPlanRequired` | crates | ❌ | ✅ 2（v5.5 新增） |
| 15 | 订阅购买 | `plan_purchase` | crates | ✅ | ✅ 17 |
| 16 | 登录注册 | `login` | native/agent/src/gateway.rs | ✅ | ✅ 8 |
| 17 | 命令面板 | `command_palette` | crates/app/src | ✅ | ✅ 16 |
| 18 | 进程退出强杀 | `spawned`/`kill` | crates/app/src | ✅ | ✅ 31 |
| 19 | 托盘 | `tray` | crates/app/src | ✅ | ✅ 52 |
| 20 | 文件冲突 | `file_conflict` | crates/downloads/src/pages | ✅ | ✅ 7 |
| 21 | 改名规则 | `download_name` | crates/downloads/src/pages | ✅ | ✅ 14 |
| 22 | 断点续传 | `resume` | native/engine/src | ✅ | ✅ 1116 |
| 23 | BT 下载 | `bt_` | native/engine/src | ✅ | ✅ 1381 |
| 24 | 离线下载 | `offline` | crates/offline/src | ✅ | ✅ 226 |

## 已知坑

- **文件级 diff 抓不到函数级删除**：v5.5 相对 v5.3 只删了 4 个文件，但抓取桌面 UI 是在保留文件内被删的，所以必须用符号级核对。
- **命令行抓取 CLI** 与桌面抓取共用 agent 端点，恢复时两处都要补。
- **yt-dlp 依赖**：抓取依赖包内 `yt-dlp.exe`（Win）/ yt-dlp（mac），打包清单第 ③ 项。

## 出包前检查流程（固定）

1. `bash scripts/check_features.sh <ref>` —— 无未解释的 0
2. 打包自查清单（三 exe + 5 DLL + yt-dlp + 启动器隧道 + 退出强杀 + 外网 200）
3. `unzip -t` 包完整性
4. Range 下载 HTTP=206
5. 落地页链接指向新包、旧包引用清零
