# PersonalOS · 设计交付包

**版本：Design baseline 1.0 | 2026-12-08 | 状态：待用户审核，未实现生产软件**

面向个人的 Windows 11 本地桌面管理中心。Mac Apple Silicon 开发、Windows x64 使用。无服务器、无需登录、核心功能离线。所有原型数据均为虚构示例。

## 三分钟开始
1. 解压，将本目录中的文件复制到 `~/WorkSpace/PersonalOS`（如果已有项目，先检查重名文件，不覆盖已有工作）。
2. 双击 `design/prototype/standalone.html` 预览。无需安装依赖或访问网络；浅/深色、导航、查询及演示操作均可使用。原型不连接真实 SQLite，不应录入真实资料。
3. 查看 `design/screenshots/` 的视觉基准，阅读 `docs/PRODUCT.md`、`docs/UI_DESIGN.md`、`docs/DECISIONS.md`。
4. 在项目目录启动 Codex，输入 `读取 AGENTS.md 和 prompts/01-kickoff.md，按其要求执行，仅完成规格审核。`
5. 审核 Codex 的设计决策后，再使用 `prompts/02-implement.md`。后续按版本执行，不一次开发全部模块。

```sh
mkdir -p ~/WorkSpace/PersonalOS
# 将压缩包解压后的文件复制进此目录
cd ~/WorkSpace/PersonalOS
git init
codex
```

## 文件导览
| 文件 | 用途 |
|---|---|
| AGENTS.md | Codex 每次进入项目都遵守的规则 |
| docs/ | 产品、架构、模型、UI、测试、隐私、风险、路线与进度 |
| specs/ | 五个阶段的 spec/plan/tasks/acceptance |
| reference/schema.sql | 可执行 SQLite 参考结构（非正式 migration） |
| reference/fixtures.json | 虚构测试场景与预期结果 |
| design/prototype/ | 独立静态交互原型 |
| design/design-tokens.json | 视觉令牌 |
| design/screenshots/ | 原型实际渲染截图 |
| prompts/ | 初始化、开发、审查、发布、接续指令 |
| tests/ | 需求追踪与人工验收清单 |

## 文档优先级
用户明确确认的需求 > AGENTS.md 硬约束 > 已批准 spec > 产品/架构文档 > 原型。原型视觉布局是参考，示例数值不是业务规则。遇到冲突记录在 DECISIONS.md 并提出解决办法，不擅自扩大范围。

不包含实际 Tauri 工程、真实用户数据、联网 API 密钥、Windows 安装包。生产应用及 Windows 实机仍需实现和验证。
