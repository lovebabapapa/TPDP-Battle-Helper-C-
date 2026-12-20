# TPDP 战斗助手 · 中文重制版

《幻想人形演舞 -梦之碎片- / Touhou Puppet Dance Performance: Shard of Dreams》战斗辅助工具的中文重制版。
它贴在游戏窗口旁边，实时显示双方人形的属性、弱点/抗性、能力值，以及技能伤害倍率；数据来自游戏内公开的 6 个内存地址和原版 `Config` 数据文件。

> 开源仓库：<https://github.com/lovebabapapa/TPDP-Battle-Helper-C-> · 许可证：[MIT](LICENSE) · 更新日志：[CHANGELOG.md](CHANGELOG.md) · 贡献指南：[CONTRIBUTING.md](CONTRIBUTING.md)

## 界面截图

| 选择窗口界面 | 战斗面板（实机） | 技能倍率（实机） |
| --- | --- | --- |
| ![选择窗口界面](docs/screenshots/picker.png) | ![战斗面板](docs/screenshots/battle-main.png) | ![技能倍率](docs/screenshots/battle-move.png) |

后两张是真实游戏窗口的实测截图：`TPDP Shard of Dreams ver1.103 (Translation Patch)`（`SoD-Extended-CN-Final.exe`，窗口模式），助手贴在游戏窗口两侧并随游戏自动切换页面。

本重制版按需求做了三件事：

1. **中文界面**：标题、按钮、状态、属性名、弱点分类、能力值名称、倍率说明、提示文字全部为中文；属性图标使用原版 CN-Fixed 的汉字图标。
2. **从工具启动游戏并自动绑定**（新增）：在选择界面顶部的「① 从工具启动游戏」里点击「选择游戏目录」，选中装有游戏主程序的文件夹（支持 `SoD-Extended-CN-Final.exe`、`sod_extended.exe`、`幻想人形演舞-ユメノカケラ-.exe` 等，选上级文件夹也会自动向下找 2 层子目录），再点击「启动游戏并自动绑定」（未选过目录时点这个按钮会先弹出目录选择，选完立即启动）。工具会以所选目录为工作目录启动游戏，自动等待它的窗口出现并绑定；目录会被记住，下次直接点启动即可。等待中可点「取消等待」，不会关闭已启动的游戏。
3. **手动匹配游戏窗口**：启动后列出当前桌面上可见的窗口，由你在列表中选中游戏窗口，再点击「绑定所选窗口」；不会擅自绑定或移动别的窗口。标题或进程名命中游戏特征（如 `幻想人形演舞 -梦之碎片-`、`TPDP …`、`SoD-Extended-CN-Final.exe`、`sod_extended.exe`）的窗口会标上「推荐游戏」。
4. **绑定后自动跟随游戏开关**：绑定成功后默认开启「自动跟随」——
   - 跟随游戏窗口的位置与大小，自动调整助手窗口尺寸，按原版 16:9 公式贴在游戏左右两侧，并让助手固定在游戏窗口的下一层（不抢焦点、不遮挡）；
   - 如果游戏窗口是 16:9 宽屏、最大化或全屏（左右放不下侧栏），自动切换成紧凑双栏侧栏，放在游戏旁边/屏幕边缘；独占全屏模式无法被普通窗口覆盖，请使用窗口或无边框全屏；
   - 游戏窗口最小化时助手一起最小化，恢复时一起恢复；
   - 自动识别战斗状态：野外地图 → 战斗面板 → 技能倍率；
   - 游戏退出后自动解除绑定并回到选择界面；
   - 关闭开关后，助手停在原地，可在左侧边栏手动点击「野外 / 战斗 / 技能」切页。
5. **位置与缩进设置**（新增）：点击顶部（或停靠时左侧栏顶部的）「设置」按钮，打开「位置与缩进设置」页，可用「－ / ＋」自己微调：
   - 窗口位置：`水平偏移 X`、`垂直偏移 Y`（-400～+400 px，步进 5 px）；
   - 侧栏内容缩进：`左侧缩进`、`右侧缩进`（0～120 px，步进 2 px，内容从游戏侧向远离游戏方向缩进）、`顶部缩进`（0～200 px，步进 5 px）；
   - `宽屏自动紧凑侧栏`开关：开启时游戏过宽/全屏自动切成屏幕边缘双栏面板；关闭后始终按原版贴合公式摆放，配合偏移自己摆；
   - 右侧有实时示意图；右侧面板和左侧卡片都显示当前数值；「恢复默认」只重置位置/缩进/紧凑开关（保留记住的游戏目录）；「保存并返回」回到游戏。
   - 每次点击立即生效并自动保存到 `Config/UserSettings.toml`（不修改原版 `AppSettings.toml`）；全部为默认值（0、紧凑开启）时与原版贴合公式完全一致。

## 使用方法

**直接使用（推荐）**：从 [Releases](https://github.com/lovebabapapa/TPDP-Battle-Helper-C-/releases/latest) 下载 `tpdp-battle-helper-v0.1.1-windows-x64.zip` 并解压到任意目录，运行 `tpdp-battle-helper.exe`。便携包已包含程序运行所需的全部素材（`Config/`、`Resources/`、`Content/Map/`），请保持它们与 exe 的相对位置不变。

**从源码运行**：

1. 启动汉化版游戏（`SoD-Extended-CN-Final.exe` 或 `sod_extended.exe`）并进入游戏。
2. 运行本工具（`cargo run --release` 生成的 `tpdp-battle-helper.exe`，或直接 `cargo run`）。
3. **最省事**：在「① 从工具启动游戏」点击「启动游戏并自动绑定」→ 选择游戏所在文件夹（第一次）→ 工具自动启动游戏并绑定窗口（也可以先点「选择游戏目录」再点启动；目录会被记住）。
4. 若已手动启动游戏：在「② 手动匹配游戏窗口」的列表里选中游戏窗口（带「推荐游戏」标记的最可能是它），点击「绑定所选窗口」。
5. 助手会自动贴到游戏窗口两侧；想换窗口时点击侧栏顶部的「换窗」，想控制是否跟随时点击「跟随:开 / 跟随:关」；想自己调位置/缩进时点击顶部或侧栏顶部的「设置」。
6. 想先看效果，可点击「演示预览」或列表最下方的「演示窗口 · 模拟游戏」——它使用内置演示数据，不读取真实游戏。

### 界面说明

- **选择窗口界面**（未绑定或点击「换窗」后）：左侧顶部是「① 从工具启动游戏」（游戏目录、`选择游戏目录`、`启动游戏并自动绑定` / `取消等待`、已识别主程序与启动提示）；中间是「② 手动匹配游戏窗口」（窗口列表、`刷新窗口列表`、`绑定所选窗口`、`演示预览`、状态行）；底部是「③ 自动跟随游戏开关」；右侧是中文界面预览（战斗面板 / 技能倍率 / 野外地图 三个标签可切换）。窗口无系统标题栏，可按住顶部深蓝标题区域拖动，右上角有 `设置`、最小化 `—` 和关闭 `×`。
- **设置界面**：标题「位置与缩进设置」，左侧卡片为 5 个步进调节行（水平/垂直偏移、左/右侧缩进、顶部缩进）、宽屏自动紧凑侧栏开关、`恢复默认`、`保存并返回`；右侧卡片为 1920×1080 桌面上 960×760 游戏窗口的实时示意图和数值汇总；顶部右侧也有 `← 返回`。
- **停靠界面**（绑定后）：
  - 左栏 = 我方人形：属性图标、弱点/抗性/免疫、能力值条（战斗页）或技能倍率图标（技能页）；野外页显示中文说明。能力值标签使用「生命 / 集弹 / 集防 / 散弹 / 散防 / 速度」。技能页的倍率提示（如「技能1 · ×2 克制」）靠近外边缘对齐：左栏左对齐、右栏右对齐，远离游戏画面。
  - 右栏 = 敌方人形（或野外地图缩略图 + 3 位地图编号）。
  - 左侧栏顶部：`跟随:开/关`、`设置`、`换窗`、`×`；右侧栏顶部：当前页面/跟随状态（演示模式还会显示「演示」）。
  - 关闭自动跟随后的手动标签：`野外`、`战斗`、`技能`。
    - 停靠时助手窗口固定在游戏窗口的下一层（每次 33 ms 更新节拍检查可见窗口的 z-order，一旦被其它窗口插到中间就自动重新贴回游戏窗口正下方），不抢焦点（`WS_EX_NOACTIVATE`），不会遮挡游戏中央画面；点击侧栏按钮不会打断游戏输入。宽屏/全屏游戏的紧凑侧栏则置顶显示但不抢焦点。

### 快捷键

- `F5`：刷新窗口列表（选择界面）
- `Enter`：绑定当前选中的窗口（选择界面）
- 鼠标滚轮：滚动窗口列表

## 规则与数值

所有会改变显示结果的数值、公式与来源都记录在 [`MECHANICS.md`](MECHANICS.md)；同一份数值也写入 [`mechanics.json`](mechanics.json)。

要点：

- 内存地址来自原版 `Config/AppSettings.toml`：`battle_flag=0x93C0DF`、`battle_context_menu=0x93C164`、`map_id=0x9969BC`、`player_puppet=0xC59FDB`、`enemy_puppet=0xC5A510`、`player_skills=0xC59FED`；如果游戏新版本偏移变化，直接编辑 `app/Config/AppSettings.toml` 即可。
- 页面切换：战斗中且菜单值 `== 2` → 技能页；战斗中其余 → 战斗页；非战斗 → 野外页。
- 属性相克、双属性弱点分类、能力值归一化（HP 250、集弹 165、集防 205、散弹 165、散防 205、速度 205）、能力条颜色公式、技能倍率图标选择，全部按原版反编译结果实现（详见 `MECHANICS.md` 与 `src/data.rs` 中的测试）。
- 贴靠几何按原版 `MainWindow.Reposition`：页面与左右侧栏内容高 = `max(游戏窗口高 - 40, 0)`（960×760 游戏 → 720 px；顶部 40 px 为标题栏/控制条区），页面宽 = `max(16:9 计算宽 - 16, 0)`，左右各 8 px 非客户区留边。
- 数据文件 `Config/Puppets.xml`（全部人形/样式/种族值/属性）和 `Config/Skills.xml`（全部技能/属性/类别/威力）在启动时读取一次。
- 用户设置 `Config/UserSettings.toml`：保存位置偏移/侧栏缩进/紧凑侧栏开关与记住的游戏目录、主程序路径；启动时读取一次，之后每次调整立即写回；删除即恢复默认。原版 `Config/AppSettings.toml` 不被修改。

## 构建与运行

环境：Windows 10/11 x64、Rust 工具链（cargo）、Windows 自带中文字体 `C:\Windows\Fonts\simhei.ttf`（没有时依次尝试 simfang/simkai/msyh/simsun；均不存在时界面会退回默认字体，中文可能显示为方块）。

```powershell
cd app
cargo build            # debug 构建
cargo run              # 启动
cargo test             # 单元测试 + --self-test / 页面截图冒烟测试
```

### 公开仓库与原版素材

> **Release 便携包已带齐素材**：`tpdp-battle-helper-v0.1.1-windows-x64.zip` 内含 exe 与 `Config/AppSettings.toml`、`Config/Puppets.xml`、`Config/Skills.xml`、`Resources/`、`Content/Map/`，解压即用（不含个人设置 `Config/UserSettings.toml`）。

公开的 Git 仓库只包含代码、文档与构建配置；从原版助手/游戏复制来的素材（`Config/AppSettings.toml`、`Config/Puppets.xml`、`Config/Skills.xml`、`Resources/`、`Content/Map/`）被 `.gitignore` 排除，**不会提交到公开仓库**。克隆仓库后，请从你自己拥有的原版 `TPDP-Battle-Helper-CN-Fixed` 目录准备素材（三选一）：

1. 运行准备脚本：

   ```powershell
   powershell -ExecutionPolicy Bypass -File scripts\prepare-assets.ps1 -Source "你的原版目录"
   ```

2. 手动把原版目录中的 `Config/AppSettings.toml`、`Config/Puppets.xml`、`Config/Skills.xml`、`Resources/Types/type_*.png`、`Resources/Effectiveness/*.png`、`Resources/UI/background_blue.png`、`Resources/UI/map_unknown.png`、`Content/Map/Map*.png` 复制到本项目根目录的对应位置。
3. 设置环境变量 `TPDP_HELPER_SRC` 指向原版目录，再执行 `cargo build`，构建脚本会自动复制。

缺少素材时项目仍可编译和启动，但界面会提示读取失败，人形/技能/属性图标与地图为空。

构建脚本 `build.rs` 会从本机原版目录（或 `TPDP_HELPER_SRC`、项目下的 `assets-source/`、项目上级的 `TPDP-Battle-Helper-CN-Fixed/`）复制上述只读资源到本项目 `app/` 下，并生成 `CREDITS.md`；找不到原版目录但本地已有素材时直接使用已有素材；两者都没有时只给出 `cargo:warning` 提示而不会中断编译。如果你移动了项目而原版目录仍在原处，构建仍可正常进行；如果原版目录不在了，已复制到 `app/` 里的文件也足够独立运行。

> 公开仓库的 CI（`.github/workflows/ci.yml`）在 Windows 上执行 `cargo build --release --locked`；如果本地存在原版素材，还会执行完整的 `cargo test --release --locked`。

### 命令行参数

- `--screenshot <file.png>`：正常启动，绘制约 120 帧后把窗口画面保存为 PNG 并退出；不会抢占焦点，Windows 上窗口保持在其它窗口后面（用于自动检查）。
- `--self-test <file.json>`：按玩家流程启动（使用临时设置文件，不碰真实的 `Config/UserSettings.toml`），先渲染选择界面与设置页，操作设置步进按钮/紧凑开关/恢复默认并核对 `UserSettings.toml` 自动保存与读回；再创建一个真实 Win32 模拟游戏窗口走相同绑定/后台轮询代码，实测助手可见窗口位置、尺寸、渲染尺寸随目标窗口移动/改尺寸/自动跟随开关切换/宽屏紧凑侧栏而变化，并验证设置偏移（水平 +20、垂直 -10）使助手同步偏移、恢复默认后回到原位；然后用第二个真实模拟窗口插到游戏与助手之间验证下一次更新节拍会重新固定回游戏窗口下一层；接着在临时游戏目录验证主程序识别（优先 `SoD-Extended-CN-Final.exe`、支持子目录）并通过真实的「启动游戏并自动绑定」动作启动本程序的 `--mock-game` 模拟游戏进程，核对等待窗口→自动绑定→跟随→关闭后解绑；再操作「选择窗口 → 绑定演示窗口 → 切换自动跟随 → 观察页面切换」，把 `move / act / hud` 三步结果写入 JSON 后退出。其中 `act` 还会用 Win32 `OpenProcess` + `ReadProcessMemory` 读取本进程内一个哨兵字节，并连续切换战斗状态 90 次确认界面不阻塞。
- `--dump-pages <dir>`：辅助调试用，把选择界面、设置页（默认/已调整）、战斗/技能/野外等页面截图写到指定目录（设置写到该目录下的 `UserSettings.test.toml`）。
- `--mock-game --title <标题> --rect x,y,w,h`：仅供 `--self-test` 使用的独立模拟游戏窗口进程（纯 Win32 窗口，不启动界面），供启动并自动绑定流程测试。

## 与原版的差异与已知限制

- **不移动游戏窗口**：原版 `Init` 会用 `MoveWindow` 把游戏窗口移到 (0,0)；重制版只把自己的窗口贴到游戏旁边/下方，不改变游戏窗口。
- **不自动扫描和自动退出**：原版每 3 秒自动按窗口标题匹配进程，并在检测到游戏退出后退出自己；重制版按需求改为手动匹配，游戏退出后自动解除绑定并回到窗口选择界面。
- **原版 XAML 像素级排版**：原版窗口布局编译在 BAML 中（BAML 本身未解码），现依据 C# 反编译中的比例设置（0.6w、0.02h、0.2h、0.25w、0.45w 等）、PNG 原始尺寸，以及原版源码树中可读的同名 XAML 文件（主侧栏 160、控件对齐、标签/条默认尺寸、技能图标贴游戏侧对齐）还原；中文界面样式仍为 `estimated`。原版程序在本机未能成功截图对比（详见 `MECHANICS.md` §9）。
- **内存地址已在真实游戏上实测**：6 个地址取自原版配置与原版 README；在 `SoD-Extended-CN-Final.exe` ver1.103（汉化补丁，窗口模式）上实测，战斗面板（人形、属性、弱点、能力值）与技能页（技能、威力、SP、倍率）数据正常（见上方截图；野外地图页未单独截图）。`--self-test` 也确认了进程打开和 `ReadProcessMemory` 功能正常；若你的游戏版本地址不同，改 `Config/AppSettings.toml` 即可。
- **窗口跟随与尺寸修复（问题 1）**：旧构建查找助手自己的窗口时，误把 NVIDIA 驱动创建的隐藏 OpenGL 辅助窗口当成助手主窗口，导致真正可见的窗口从未被移动/缩放。现在只选择可见的助手主窗口；`--self-test` 用真实 Win32 模拟窗口验证了 960×760 跟随、改尺寸 1100×820（助手 1386×820）、关闭/重开自动跟随开关、1600×900 宽屏紧凑侧栏（560×900）和“不抢焦点”。已在真实游戏窗口（`SoD-Extended-CN-Final.exe`，窗口模式）实测贴靠跟随（见上方截图）。
- **技能倍率提示位置与窗口层级**：技能页的倍率提示文字改为靠近外边缘对齐（左栏左对齐、右栏右对齐），远离游戏画面；技能图标列本身仍按原版 XAML 贴游戏侧（左栏右对齐、右栏左对齐）。四个技能 id 任一为 0 时显示空白（按原版 `PageBattleMove.Loop` 门控），倍率图标按 `ReplaceEffectivenessImage` 的精确相等表匹配。普通贴合时助手由每次 33 ms 更新节拍检查可见窗口层级，并直接插到绑定游戏窗口的正下方（下一层）；其它窗口插入中间时自动贴回，不再沉到所有窗口最底（`HWND_BOTTOM`）；与自动跟随开关是否开启无关，稳态下只做查询、不做跨进程写入；宽屏/全屏的紧凑侧栏仍置顶显示但不抢焦点。`--self-test` 用两个真实模拟窗口验证：初始直接位于游戏窗口下一层、插入其它窗口打断后自动恢复。已在真实游戏窗口（窗口模式）实测（见上方截图）。
- **进入战斗防卡死（问题 2）**：游戏窗口位置、最小化状态、进程存活和 6 个内存地址的读取全部移到后台工作线程（33 ms 轮询），绘制线程只读线程通道快照；不再每帧拿游戏窗口句柄做层级调整，也不在绘制线程直接等待游戏进程；恢复最小化不抢焦点；战斗页不再按 `map_id` 加载地图纹理。自检中连续切换战斗状态 90 次界面未阻塞。旧版卡死的确切触发点未能在真实游戏中复现，请在真实游戏里确认。
- **人形/技能名称**保留 `Puppets.xml` / `Skills.xml` 中的英文/日文原文；其余界面文字均为中文。
- **不注入、不修改游戏**：只做 `OpenProcess` + `ReadProcessMemory` 和窗口位置跟随；不需要管理员权限（除非游戏以更高权限运行导致无法打开进程）。
- **位置/缩进设置与启动游戏（本轮新增，`estimated`）**：设置项与 `Config/UserSettings.toml` 为原版没有的新增；默认值不改变原版贴合结果。`--self-test` 用模拟窗口与 `--mock-game` 子进程实测了设置即时生效、自动保存/读回、偏移跟随与「选择目录→启动→等待窗口→自动绑定→解绑」；**系统文件夹选择对话框（`SHBrowseForFolderW`）需要你手动点选，未自动测试**；真实 `SoD-Extended-CN-Final.exe` / `sod_extended.exe` 的实际启动、是否需要管理员权限、以及真实游戏窗口能否被自动绑定，未在本次测试中启动验证，若游戏自身还会二次拉起子进程或弹出启动器窗口，请以实际运行结果为准（仍可在列表中手动绑定）。侧栏缩进对真实游戏窗口的目视效果也未实测。

## 文件与来源

- [`CREDITS.md`](CREDITS.md)：逐项列出从原版 `TPDP-Battle-Helper-CN-Fixed` 引入的全部文件及来源路径。
- [`MECHANICS.md`](MECHANICS.md)：规则、数值、公式、证据索引与未确认项。
- [`mechanics.json`](mechanics.json)：与 `MECHANICS.md` 对应的机器可读数值表。
- [`LICENSE`](LICENSE)：MIT 许可证（仅覆盖本重制版代码与文档，不覆盖原版素材）。
- [`CONTRIBUTING.md`](CONTRIBUTING.md)：开发环境、素材准备、测试与 PR 要求。
- [`CHANGELOG.md`](CHANGELOG.md)：版本更新记录。
- [`scripts/prepare-assets.ps1`](scripts/prepare-assets.ps1)：从本地原版目录复制素材的准备脚本（纯 ASCII，Windows PowerShell）。
- [`.github/workflows/ci.yml`](.github/workflows/ci.yml)：Windows 持续集成构建与测试。
- `src/main.rs`：界面、交互、自检/截图流程；`src/win.rs`：Win32 窗口与内存；`src/data.rs`：属性表、XML 数据与配置解析；`src/game.rs`：状态读取/页面规则/贴靠几何；`src/ui.rs`：侧栏与绘制。
- 原始项目与汉化说明见原版目录 `README.md`；原版素材的版权归其各自权利人所有，不包含在 MIT 许可证范围内（公开 Git 仓库不提交素材，Release 便携包中随包提供）。

## 开源与贡献

- **许可证**：[MIT](LICENSE)。本重制版的 Rust 代码与文档以 MIT 许可证发布；原版游戏与助手素材的权利仍归其各自权利人所有，不包含在 MIT 许可证范围内。
- **仓库地址**：<https://github.com/lovebabapapa/TPDP-Battle-Helper-C->
- **参与贡献**：欢迎提交 Issue 与 Pull Request，请先阅读 [`CONTRIBUTING.md`](CONTRIBUTING.md)。
- **素材政策**：请勿在 Issue、PR 或提交中上传原版游戏数据、地图、属性图标或完整安装包；Release 便携包中的素材仅随发行包提供。从源码构建需要素材时，请从你自己拥有的原版文件本地准备。
- **上游参考**：原项目 [amobiusv/TPDP-Battle-Helper-C-](https://github.com/amobiusv/TPDP-Battle-Helper-C-) 与汉化分支 [lovebabapapa/TPDP-Battle-Helper-C-](https://github.com/lovebabapapa/TPDP-Battle-Helper-C-)。
