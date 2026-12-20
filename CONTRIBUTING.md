# 贡献指南

感谢你愿意改进 **TPDP 战斗助手 · 中文重制版**！

## 行为准则

- 保持友善、尊重不同的游戏版本与系统环境。
- 不要在 Issue、PR 或提交里上传原版游戏的完整安装包、地图、属性图标、人形/技能数据等受版权保护的文件。
- 不要提交从原版程序反编译得到的整段代码；规则与数值请以说明文字和独立实现的形式写进代码与 `MECHANICS.md`。

## 开发环境

- Windows 10/11 x64
- [Rust 稳定版工具链](https://rustup.rs/)（`cargo`）
- 系统自带中文字体（如 `C:\Windows\Fonts\simhei.ttf`）

## 准备原版素材（仅本地使用，不提交）

公开仓库不包含原版助手/游戏素材。克隆后请从你自己拥有的原版 `TPDP-Battle-Helper-CN-Fixed` 目录复制素材，三选一：

1. 运行脚本：

   ```powershell
   powershell -ExecutionPolicy Bypass -File scripts\prepare-assets.ps1 -Source "你的原版目录"
   ```

2. 手动把原版目录里的 `Config/AppSettings.toml`、`Config/Puppets.xml`、`Config/Skills.xml`、`Resources/Types`、`Resources/Effectiveness`、`Resources/UI`（`background_blue.png`、`map_unknown.png`）、`Content/Map/Map*.png` 复制到项目根目录对应位置。
3. 设置环境变量 `TPDP_HELPER_SRC` 指向原版目录后再执行 `cargo build`，构建脚本会自动复制。

缺少素材时项目仍可编译和启动，但界面会提示读取失败，人形/技能/属性图标与地图为空。

## 构建与测试

```powershell
cargo build --release
cargo test --release
cargo run --release
```

辅助命令：

- `cargo run --release -- --screenshot shots/now.png`：绘制约 120 帧后保存窗口截图并退出。
- `cargo run --release -- --self-test shots/self-test.json`：按玩家流程运行自检并写入 JSON。
- `cargo run --release -- --dump-pages shots/pages`：导出各页面截图。

提交 PR 前请确认：

- `cargo build --release` 通过；
- `cargo test --release` 通过（需要本地原版素材）；
- 改动涉及数值/规则时，同步更新 `MECHANICS.md` 与 `mechanics.json`，并标明来源或 `estimated`；
- 没有把 `target/`、`shots/`、`Config/UserSettings.toml` 或原版素材加入提交（`.gitignore` 已默认忽略）。

## 代码结构

| 文件 | 作用 |
|---|---|
| `src/main.rs` | 界面流程、交互、设置页、启动游戏与自检/截图模式 |
| `src/win.rs` | Win32 窗口枚举、位置/层级、内存读取、模拟游戏窗口 |
| `src/data.rs` | 17 属性相克表、`Puppets.xml` / `Skills.xml` 解析、配置与用户设置 |
| `src/game.rs` | 战斗状态判定、页面切换、贴靠几何与窗口绑定 |
| `src/ui.rs` | 选择页、停靠侧栏、战斗/技能/野外面板绘制 |
| `tests/smoke.rs` | `--self-test` 与页面截图冒烟测试 |
| `build.rs` | 从本机原版目录复制素材（可省略）并生成 `CREDITS.md` |
| `MECHANICS.md` / `mechanics.json` | 数值、公式、证据与未确认项 |

## 提交与 PR

- 一个 PR 尽量只做一件事，标题写清楚改动内容。
- 说明复现步骤、测试环境与验证结果；界面改动请附截图（截图里不要包含你不愿公开的本地路径）。
- 参与贡献即表示你同意以 MIT 许可证发布你的代码改动；原版素材仍归其原作者/权利人所有，不在许可证覆盖范围内。

## 安全问题

本工具只读取游戏进程内存与窗口位置，不注入、不写入游戏。若发现会修改游戏、绕过权限或泄露本地隐私的问题，请通过 Issue 说明（不要附带个人路径或账号信息）。
