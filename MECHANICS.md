# MECHANICS — TPDP Battle Helper 中文重制版

这份表记录所有会改变玩法或显示结果的数值、公式和规则。来源分三类：

- **原版配置**：`Config/AppSettings.toml`、`Config/Puppets.xml`、`Config/Skills.xml`
- **原版反编译**：`TPDP Battle Helper.exe`（本机 .NET apphost）与 `TPDP Battle Helper.dll`（.NET 8 IL-only 程序集）
- **估计/重制新增**：原版没有、为了「中文界面 / 手动匹配 / 自动跟随开关」加入的部分，明确标为 `estimated`

> 本重制版按原版规则只**读取**游戏内存，不写入、不注入、不修改游戏文件，也不像原版那样调用 `MoveWindow` 移动游戏窗口。

---

## 0. 原版二进制与函数地址的读法

| 文件 | SHA-256 | 大小 | 形式 |
|---|---|---|---|
| `TPDP Battle Helper.exe` | `cc53a30364a825ce7e7d2b794ca0b250ff1d5a26b866d598f213e204736b6318` | 152,064 B | x64 原生 PE，**.NET 8 apphost（启动器）**；native 入口 `0x140011ad0`；521 个 native 函数、565 条字符串、120 个导入（12 个 DLL） |
| `TPDP Battle Helper.dll` | `86ef9e85a88518b382de70f55e80fd1e769197a518c9cb5134038af4f121c9e3` | 63,488 B | PE32、IL-only、AnyCPU 的 **.NET 8 程序集**；20 个类型、122 个方法（118 个有 IL 体）、226 个字段；模块引用 `user32.dll`、`kernel32.dll`；程序入口 `TPDP_Battle_Helper.App::Main` RVA `0x22BB` / VA `0x4022BB` |

**为什么实际逻辑在 DLL 里：**

- 对 `TPDP Battle Helper.exe` 运行 `native_strings_find`（正则 `hostfxr|TPDP|Battle|Helper|MainWindow|battle|GameHook|Settings|runtimeconfig|deps.json`）找到 13 条命中：除 rsrc 版本/资源名外，全是 apphost/hostfxr 诊断文本与一个托管绑定名——`hostfxr.dll` 在 VA `0x14001d0d0`，`TPDP Battle Helper.dll` 在 VA `0x140024180`（引用来自 `sub_14000f350` 的 `0x14000f378`）。Deep 模式 `native_function_pseudocode` 逐个读取：
  - `FUN_14000f350`（`0x14000f350`）：用 `MultiByteToWideChar(0xfde9, ...)` 把 `TPDP Battle Helper.dll` 转为 UTF-16 作为绑定的托管 DLL 名，并比较 bundle 标记/报错；没有游戏逻辑。证据 `ev_c3ade98785076edb8e3de9186f507b4f0792fb8111e58949d8a28796debd20e8`（135 行伪 C）。
  - `FUN_140001140`（`0x140001140`）：解析 `hostfxr.dll` 路径并调用 `FUN_14000be70` 加载；失败时打印 `The library %s was found, but loading it from %s failed`。证据 `ev_f1223e7a10666c8b5536481bd06c56c169d3a2bae7ca1c58d5908cf74e1d7529`（85 行伪 C）。
  - `FUN_14000f6b0`（`0x14000f6b0`）：apphost 主加载函数，解析自身路径、调用 `FUN_14000f350` 取托管 DLL 名、`FUN_140001140` 解析 hostfxr，再用 `GetProcAddress(local_f8, "hostfxr_main_startupinfo"/"hostfxr_main"/"hostfxr_main_bundle_startupinfo")` 并转发调用。证据 `ev_4d1a0a38533ac390abfc0274548699ca6df6979fe89a3ca2ebd5ab5042f65583`（432 行伪 C）。
  - `FUN_14000ec60`（`0x14000ec60`）：在当前目录/环境变量/默认安装位置查找 `hostfxr.dll` 并加载。证据 `ev_5395e0022f4085f625eb1703f4f2742599f28e02c676f0975d370880ad65a065`（283 行伪 C）。
  上述四个 native 函数只完成 .NET host 启动，无窗口匹配/内存读取/面板逻辑。旧证据：`ev_0ea595341a9b27fb3b98cde492206309dd9533d419c5ff3e385e33b2857cf29c`（141 条 native 字符串）、`ev_e5d5058232396bd7cc7356821e99cf6bd172e92e8898172e8c0090d0b5c87d9a`、`ev_cb21bdecbe5d7175c1ba67fb9c7cafa840d3a641f21b04db04ec2e72d59040bb`。
- 对 DLL 运行 `native_functions_list` 只找到入口 thunk `_CorExeMain`（RVA `0x10A82` / VA `0x410A82`）；Deep 模式 `native_function_pseudocode` 对该地址给出 `_CorExeMain()` 间接跳转（证据 `ev_472372bcb00ec72204ea6106a10cdc31021207d89866a811717c0fc83b6b9169`；旧证据 `ev_ab02534e87e9153238b2a32b44ae308a830a5863cbb93c38f46075824193cefc`）。
- 托管字符串放在 DLL 的 `.text`（元数据 `#Strings` / `#US` 堆）中，不在数据段，所以 `native_strings_find`（只搜索数据段）对 DLL 只命中 5 条 `.rsrc` 资源字符串（证据 `ev_cef9ba89600d9e5637b35cbde84cbddd5fb9a7d4f430ab756ce68020d21f38e7`；旧证据 `ev_ed0ac6a27c6101fc53abb0c82112870e56833d05f2d01d9c4314a42a4b601fe9` 返回 0 条）。改用 `native_bytes_find` 可在 VA `0x40B164`（文件偏移 `0x9364`，`.text`）找到 UTF-16 的 `battle_flag`（证据 `ev_49cfadac0fb3642d34077863113187240a19ace4e0f0888f44b4690591998511`），并在 VA `0x40B014`（文件偏移 `0x9214`，`.text`）找到 UTF-16 的 `AppSettings.toml`（证据 `ev_6855f8f2687d9f245b5b4eb9e07b737f72860a6f713ec6e339442c123cc1057d`）。对这两个地址用 `native_xrefs_list` 都返回 0 条引用（证据 `ev_870b909e3019c68dfe64c74b6f5e7a384aa559900e1f3d4d7516c4421e7c1590`、`ev_7c2ac8f91b286f0f6b01565cb9a0e8f026d5cbe1ae2e8da7def7f530bf8f1835`），因为 IL 通过元数据 token（`ldstr`）引用字符串，不走 native xref。
- Deep 模式的 Ghidra 不能反汇编托管的 IL 体（例如对 `0x4020B4` = `App::LoadSettings` RVA `0x20B4`，以及本次复核对 `0x40232C` = `GameHook.Init` RVA `0x232C`，工具均报告 `Ghidra could not disassemble code at this address`）。因此原版逻辑用托管反编译器 ILSpy 按类型逐个读取，方法地址取自托管元数据（`managed_members_list`，证据 `ev_08fd555815cd098a3f95fdb68e80aed68df7dd43e78d2480c864eb16f478d0ab`），每个方法带有 `rva`。

**地址约定：** 下表 `RVA` 是 IL 方法体在 PE 内的相对虚拟地址（`managed_members_list` 的 `rva`）；程序集映像基址为 `0x400000`，所以 **VA = 0x400000 + RVA**。P/Invoke（`GetWindowRect`、`MoveWindow`、`OpenProcess`、`ReadProcessMemory`）在元数据里 `rva = 0`，运行时由 `user32.dll` / `kernel32.dll` 导入解析（token 见各表）。

### 0.1 方法地址总表（`TPDP Battle Helper.dll`）

| 类型 | 方法 | RVA | VA |
|---|---|---|---|
| `App` | `OnStartup` | `0x2050` | `0x402050` |
| `App` | `LoadSettings` | `0x20B4` | `0x4020B4` |
| `App` | `InitializeComponent` | `0x22A8` | `0x4022A8` |
| `App` | `Main` | `0x22BB` | `0x4022BB` |
| `App` | `.ctor` | `0x22CE` | `0x4022CE` |
| `App` | `<OnStartup>b__7_0`（3 秒定时器回调） | `0x22E4` | `0x4022E4` |
| `GameHook` | `get_IsHooked` | `0x231F` | `0x40231F` |
| `GameHook` | `Init` | `0x232C` | `0x40232C` |
| `GameHook` | `FindGameBounds` | `0x2470` | `0x402470` |
| `GameHook` | `ReadAddress` | `0x24DC` | `0x4024DC` |
| `GameHook` | `.ctor` / `.cctor`（地址默认值） | `0x2527` / `0x2530` | `0x402527` / `0x402530` |
| `GameHook` | `GetWindowRect`（P/Invoke, token `0x06000007`） | `0` | 导入 |
| `GameHook` | `MoveWindow`（P/Invoke, token `0x06000008`） | `0` | 导入 |
| `MainWindow` | `.ctor` | `0x2594` | `0x402594` |
| `MainWindow` | `Reposition` | `0x25F0` | `0x4025F0` |
| `MainWindow` | `ScreenTransition` | `0x2704` | `0x402704` |
| `MainWindow` | `InitializeComponent` / `Connect` | `0x2814` / `0x2844` | `0x402814` / `0x402844` |
| `PageBattleMain` | `.ctor` | `0x2871` | `0x402871` |
| `PageBattleMain` | `Loop` | `0x2898` | `0x402898` |
| `PageBattleMain` | `SetPlayerTypes` | `0x2ADC` | `0x402ADC` |
| `PageBattleMain` | `SetEnemyTypes` | `0x2C60` | `0x402C60` |
| `PageBattleMain` | `SetPlayerWeaknesses` | `0x2DE4` | `0x402DE4` |
| `PageBattleMain` | `SetEnemyWeaknesses` | `0x2F50` | `0x402F50` |
| `PageBattleMain` | `PopulateResistanceImages` | `0x30BC` | `0x4030BC` |
| `PageBattleMain` | `SetPlayerBaseStats` | `0x322C` | `0x40322C` |
| `PageBattleMain` | `SetEnemyBaseStats` | `0x397C` | `0x40397C` |
| `PageBattleMain` | `InitializeComponent` / `Connect` | `0x40CC` / `0x40FC` | `0x4040CC` / `0x4040FC` |
| `PageBattleMove` | `.ctor` | `0x44C4` | `0x4044C4` |
| `PageBattleMove` | `Loop` | `0x44EC` | `0x4044EC` |
| `PageBattleMove` | `ReadU16` | `0x47F8` | `0x4047F8` |
| `PageBattleMove` | `SetPlayerTypes` | `0x481C` | `0x40481C` |
| `PageBattleMove` | `SetEnemyTypes` | `0x49A0` | `0x4049A0` |
| `PageBattleMove` | `SetPlayerWeaknesses` | `0x4B24` | `0x404B24` |
| `PageBattleMove` | `SetEnemyWeaknesses` | `0x4C90` | `0x404C90` |
| `PageBattleMove` | `PopulateResistanceImages` | `0x4DFC` | `0x404DFC` |
| `PageBattleMove` | `SetPlayerSkills` | `0x4F6C` | `0x404F6C` |
| `PageBattleMove` | `ReplaceEffectivenessImage` | `0x51F8` | `0x4051F8` |
| `PageBattleMove` | `InitializeComponent` / `Connect` | `0x535C` / `0x538C` | `0x40535C` / `0x40538C` |
| `PageOverworld` | `.ctor` | `0x5600` | `0x405600` |
| `PageOverworld` | `Loop` | `0x5628` | `0x405628` |
| `PageOverworld` | `SetMinimapImage` | `0x56E8` | `0x4056E8` |
| `PageOverworld` | `InitializeComponent` / `Connect` | `0x57D4` / `0x5804` | `0x4057D4` / `0x405804` |
| `Kernel32` | `OpenProcess(Process, flags)` | `0x5877` | `0x405877` |
| `Kernel32` | `OpenProcess` / `ReadProcessMemory`（P/Invoke, token `0x06000030` / `0x06000032`） | `0` | 导入 |
| `ElementalType` | `.ctor` | `0x588E` | `0x40588E` |
| `ElementalType` | `Init` | `0x58AC` | `0x4058AC` |
| `ElementalType` | `FindByName` | `0x5ECC` | `0x405ECC` |
| `ElementalType` | `DefensivelyIsWeakTo` | `0x5F03` | `0x405F03` |
| `ElementalType` | `DefensivelyIsResistantTo` | `0x5F0B` | `0x405F0B` |
| `ElementalType` | `DefensivelyIsImmuneTo` | `0x5F13` | `0x405F13` |
| `ElementalType` | `OffensivelyIsStrongAgainst` | `0x5F1C` | `0x405F1C` |
| `ElementalType` | `OffensivelyIsIneffectiveAgainst` | `0x5F64` | `0x405F64` |
| `ElementalType` | `OffensivelyIsUselessAgainst` | `0x5FAC` | `0x405FAC` |
| `ElementalType` | `AttackMultiplierAgainst(ElementalType)` | `0x5FF4` | `0x405FF4` |
| `ElementalType` | `AttackMultiplierAgainst(ElementalType, ElementalType)` | `0x6054` | `0x406054` |
| `ElementalType` | `.cctor`（17 个属性静态字段） | `0x6088` | `0x406088` |
| `PuppetEntity` | `get_PuppetStyle` / `get_PuppetSpecies` | `0x62A6` / `0x629E` | `0x4062A6` / `0x40629E` |
| `PuppetEntity` | `FindPuppet` | `0x62C4` | `0x4062C4` |
| `PuppetStats` | `.ctor`（解析 XML 六项种族值） | `0x6378` | `0x406378` |
| `SkillCategory` | `FindByName` | `0x64C8` | `0x4064C8` |
| `SkillCategory` | `.cctor`（FOCUS/SPREAD/STATUS） | `0x6500` | `0x406500` |
| `SkillDex` | `Init` | `0x6574` | `0x406574` |
| `SkillDex` | `FindSkill` | `0x6618` | `0x406618` |
| `SkillDexEntry` | `.ctor`（解析 Skills.xml） | `0x6690` | `0x406690` |
| `PuppetDex` | `Init` | `0x68E4` | `0x4068E4` |
| `PuppetDexEntry` | `.ctor`（解析 Puppets.xml / styles） | `0x69BC` | `0x4069BC` |
| `StyleDexEntry` | `.ctor`（type1/type2/ability/baseStats） | `0x6BBC` | `0x406BBC` |
| `StyleDexEntry` | `IsSuperWeakTo` | `0x6CC0` | `0x406CC0` |
| `StyleDexEntry` | `IsWeakTo` | `0x6D30` | `0x406D30` |
| `StyleDexEntry` | `IsResistantTo` | `0x6E20` | `0x406E20` |
| `StyleDexEntry` | `IsSuperResistantTo` | `0x6F10` | `0x406F10` |
| `StyleDexEntry` | `IsImmuneTo` | `0x6F80` | `0x406F80` |
| `ElementalType+ElementalTypeComparer` | `Compare`（按 `Id` 升序） | `0x6FF0` | `0x406FF0` |
| `SkillCategory+SkillCategoryComparer` | `Compare`（按 `Id` 升序） | `0x700B` | `0x40700B` |

证据：方法地址 `ev_08fd555815cd098a3f95fdb68e80aed68df7dd43e78d2480c864eb16f478d0ab`、`ev_3033a02104a02dfc9df3e9c0f5d73e7fc1c5412fcf7c001afa1d36c2a8fd5981`（GameHook）、`ev_d0691395b834546bc393984bda8011765ca38cc95ab38f4d744b32f491296377`（MainWindow）、`ev_822571feda6b1a9e6ea973790f682bff1b8b6a18480ef1473543745c3961b4ea`（PageBattleMain）、`ev_ea1804ccdaf6454bdde44664925385ee0a41560281a3452e5deb65e188d89592`（PageBattleMove）、`ev_c249e888c3c661819196d3d6187d45314ca011873e49c4c39fc3205b1a054d63`（PageOverworld）、`ev_dc804525806e6293bb1c82d47f12d98d096ee0c70571ab889bf01672220bed88`（GameHook IL，含 `OpenProcess(1040,true,pid)`、`MoveWindow`、前缀匹配与地址截断细节）、`ev_8ac789b4a1af80627866dc9cd009cdcce8c260bfafcb126ff3cbdf2465255f32`（MainWindow IL）。

### 0.2 本次 Deep 模式复核（原生 + 托管）

- 主程序 `TPDP Battle Helper.exe`（active target `t_cc53a30364a8`）：`native_strings_find` 宽正则（`main|window|process|memory|read|config|setting|title|layout|position|page|stat|attack|type|damage|key|vk|mouse|hook|dll|dotnet|runtime|framework|version|error|fail|warning|battle|puppet|skill`）返回 **144** 条字符串（`ev_bdfe9aad17ce2a2c40bebb678eeb79f2e146236583dd75fa997c7652e07f4499`），全部是 .NET apphost 的 hostfxr/运行库诊断、环境变量与 PE 导入/版本资源文本；没有 `battle_flag`、`AppSettings.toml` 或面板数值等业务字符串。用 `native_function_pseudocode` 逐个读取这些字符串引用的原生函数：
  - `FUN_14000f350`（`0x14000f350`，`ev_c3ade98785076edb8e3de9186f507b4f0792fb8111e58949d8a28796debd20e8`）：把绑定名 `TPDP Battle Helper.dll` 转为 UTF-16，并比较两段 32 字符常量 `c3ab8ff13720e8ad9047dd39466b3c89` / `74e592c2fa383d4a3960714caef0c4f2`，判断 apphost 是否绑定托管 DLL；无游戏逻辑。
  - `FUN_140001140`（`0x140001140`，`ev_f1223e7a10666c8b5536481bd06c56c169d3a2bae7ca1c58d5908cf74e1d7529`）：检查路径并调用 `FUN_14000be70` 加载 `hostfxr.dll`；无游戏逻辑。
  - `FUN_14000f6b0`（`0x14000f6b0`，`ev_4d1a0a38533ac390abfc0274548699ca6df6979fe89a3ca2ebd5ab5042f65583`）：apphost 主加载，解析自身路径、调用 `FUN_14000f350` / `FUN_140001140`，用 `GetProcAddress` 转发 `hostfxr_main`、`hostfxr_main_startupinfo`、`hostfxr_main_bundle_startupinfo`；无游戏逻辑。
  - `FUN_14000ec60`（`0x14000ec60`，`ev_5395e0022f4085f625eb1703f4f2742599f28e02c676f0975d370880ad65a065`）：从环境变量/注册表/默认位置寻找 `hostfxr.dll`；无游戏逻辑。
  结论：exe 原生层只负责启动 .NET 运行时，不能从它得到业务常量；真实值、公式和规则全部在托管 DLL 的 IL 中。
- 业务逻辑在 `TPDP Battle Helper.dll`（本次也以 `core_target_open` 打开为托管目标 `t_86ef9e85a885`）。重新运行 `managed_members_list`（20 类型 / 122 方法 / 226 字段，`ev_08fd555815cd098a3f95fdb68e80aed68df7dd43e78d2480c864eb16f478d0ab`）确认方法 RVA，并用 `managed_ilspy_decompile` 重新全量反编译（2,562 行，`ev_5c1de8edc25f9bce99a2005f620183715facb90f3425036aae426edb707da2f2`）以及逐类型读取 `PageBattleMove`（576 行，`ev_04cccdd56265f83e2f8091f34b3f2c35c16b40a8019d0d4e9cd3dfafbcb6ecb5`）、`PageBattleMain`（683 行，`ev_b93ff376b201df4c4677f19dc06f6ed914de45db9a0f83244a169c27a8067623`）、`PageOverworld`（123 行，`ev_c4e569735cbe6dd6ba71677e18bae245df6e4cdbb05ae1a730aa52838ba58f26`）。本轮把新确认的三条规则落实到构建：技能页四个技能 id 全非零 + 敌方有效门控（§7）、倍率图标精确相等匹配（§7）、技能图标贴游戏侧边缘对齐（§7/§8.1）。
- 同时只读核对了原版随源码树附带的 XAML：`TPDP_SoD_CN_Final\TPDP-Battle-Helper.CN-Fixed-src\TPDP Battle Helper\MainWindow.xaml`、`Views\PageBattleMain.xaml`、`Views\PageBattleMove.xaml`、`Views\PageOverworld.xaml`。确认了主侧栏 `Grid Width=160`、页面背景 64×64 `VisualBrush`、类型图标 `HorizontalAlignment=Right/Left`、技能图标列 `player_skills_left`（右对齐）/`player_skills_right`（左对齐）、能力值标签固定 `Height=20` / 条初始 `Height=12` 再由 `SetPlayerBaseStats` 覆写 `0.02h` 等布局细节。

### 0.3 本轮 Deep 复核（重新打开 exe/DLL、逐函数读取并落实）

- 用 `core_target_open` 重新打开 `TPDP Battle Helper.exe`（`t_cc53a30364a8`）与 `TPDP Battle Helper.dll`（`t_86ef9e85a885`）。
- exe 的 `native_strings_find`（数据段/资源段）：`battle_flag`、`AppSettings`、`windowName`、`MainWindow`、`ElementalType` 均 0 条（证据 `ev_6d8f807c7a1b5be8986160ad7689e0c7d13359de97e9dfb5ebfd158c7233a536`、`ev_9ab86c50825682377fd3be4c4254a1c4914e9dd13600605643b6b1b879902be4`、`ev_43fefebfac46318ec1321cdf1a71db6fcc5301630eccfaad62c2bb181b86064f`、`ev_1a9bd239003acd3c6db4c3f63a699a1ea3096d2477fd233deaaba0b006447323`、`ev_9690f76e4834cd8d270d20b7ded13c5acbb4cb36a1f6afd05a8cc58ccea9ac61`）；`TPDP` 6 条（`.data` `0x140024180` 的 `TPDP Battle Helper.dll`，引用来自 `0x14000f378` / `FUN_14000f350`，其余 5 条为 `.rsrc` 版本/资源名，`ev_39ec7bb2616aaf6e02e49acc458e41a6436b7eea26044ca19e9c1bb6fc070300`）；`hostfxr` 7 条（`hostfxr_main_bundle_startupinfo` `0x14001d060`、`hostfxr_set_error_writer` `0x14001d080`、`hostfxr_main_startupinfo` `0x14001d0a0`、`hostfxr_main` `0x14001d0c0`、`hostfxr.dll` `0x14001d0d0` 及 2 条日志，引用来自 `FUN_140001140`、`FUN_14000ec60`、`FUN_14000f6b0`、`FUN_14000e3a0`，`ev_1805d5d953b301d972e1439c5bea832c338e32588ab4725aaa37232e915ce217`）；`dll` 25 条（导入/诊断/绑定名，`ev_34401de312872e25c2211cf94401ed9ab6181c2915ee308e4a8911a832101caa`）。
- 顺着字符串引用用 `native_function_pseudocode` 读取 exe 原生函数（Deep/Ghidra）：
  - `FUN_14000f350`（`0x14000f350`，135 行）：把绑定名 `TPDP Battle Helper.dll` 转 UTF-16，比较两段 32 字符常量判断 apphost 是否绑定 DLL；`ev_e5d5058232396bd7cc7356821e99cf6bd172e92e8898172e8c0090d0b5c87d9a`。
  - `FUN_140001140`（`0x140001140`，85 行）：解析并加载 `hostfxr.dll`；`ev_cb21bdecbe5d7175c1ba67fb9c7cafa840d3a641f21b04db04ec2e72d59040bb`。
  - `FUN_14000f6b0`（`0x14000f6b0`，432 行）：apphost 主加载，解析自身路径、调用前两个函数、`GetProcAddress` 转发 `hostfxr_main` / `hostfxr_main_startupinfo` / `hostfxr_main_bundle_startupinfo`；`ev_1194d295af69b66dbf66e57bc6683c647d89086a7127c427bf5cd4a20fb06d95`。
  - `FUN_14000ec60`（`0x14000ec60`，283 行）：从环境变量/注册表/默认安装位置查找 `hostfxr.dll`；`ev_e15d72465bdf151626ecaac2dad0d16b71a9fceef6738d9ffd3919d37f6ceaeb`。
  - `FUN_14000e3a0`（`0x14000e3a0`，239 行）：在 fx resolver 目录中挑选最新版本子目录并解析 `hostfxr.dll`；`ev_68209db5b4f5529c55d2d554e4573327f83e9e4e7dd08367e8da8532b10cc5dc`。
  这些原生函数仍只负责 .NET 启动链，没有窗口匹配、内存读取或面板规则；业务常量都在托管 DLL。
- 托管 DLL 的 `native_strings_find` 仍受数据段限制：`battle_flag` 0 条（`ev_64e47b969ccc8e29a7a605d123c56d6eeb7b73596b32bd8b1de18b2272aa6b13`）、设置/消息正则 `AppSettings|battle_context_menu|player_skills|window_aspect_ratio|titlebar_height|game_title|ElementalType|MainWindow` 0 条（`ev_35b92d013373025bb36ca97c09d96cf29eb1f4878afb24f134e2b6932cb4d635`）、`Settings` 0 条（`ev_dee350c137bb02f3cbfdf38a6d406fc743f25b14cb8cec3e1ef10ba5f5b2b8b1`）、`TPDP` 仅 5 条 `.rsrc`（`ev_2b2d943f3e059e87b77aaf8483002ed9056beb30b453d380dff65afac27ac232`）。用 `native_bytes_find`（UTF-16LE）在 `.text` 命中 `battle_flag`：VA `0x40B164` / 文件偏移 `0x9364`（`ev_0c11d5951f8cf0b2d3759d871d41693d91a203b2631883a860c916bdc4b3060a`）。对托管方法 `GameHook.Init`（VA `0x40232C`）和 `PageBattleMove.ReplaceEffectivenessImage`（VA `0x4051F8`）调用 `native_function_pseudocode` 均返回 `Ghidra could not disassemble code at this address`，故仍按元数据 RVA 用 ILSpy 读取。
- 托管 DLL 重新运行 `managed_members_list`：20 类型 / 122 方法 / 118 个 IL 体 / 226 字段（`ev_51ab081ef40ba90e551f11d0fa6fa1fa91d96291942a929995b953ccfb1a6e7e`）；重新全量 ILSpy 反编译 2,562 行（`ev_83d6e5d6a4d896544248b81f12c69c8e2cbcded6f7be896fb773fa2a5a3b85af` 第 0–1199 行、`ev_1cacff6464bf4ad287576e19a0de998a16452e9973c3dc4602d66d14852b98a4` 第 1200–2561 行，退出码 0）。逐方法核对后，本轮把两条此前未完全一致的原版规则改入构建：
  1. **能力值条不截断（真实数据存在 n > 1）**：`PageBattleMain.SetPlayerBaseStats`（RVA `0x322C` / VA `0x40322C`）与 `SetEnemyBaseStats`（RVA `0x397C` / VA `0x40397C`）的 `n` 直接是 `HP/250.0`、`FAtk/165.0`、`FDef/205.0`、`SAtk/165.0`、`SDef/205.0`、`Spd/205.0`，**没有 clamp**；`Config/Puppets.xml` 实有三条 HP 255、FDef 255、SDef 255 的样式。重制版去掉 `data::stat_normalised` 的 `clamp(0,1)`，并把 `data::stat_bar_rgb` 改为复刻 .NET x64 unchecked `(byte)(double)`（向零截断取 int32 低 8 位；用 .NET 实测 `n=255/250 → RGB(251,4,65)`、`n=255/205 → RGB(194,61,79)`，与 `stat_bar_rgb` 测试一致）。
  2. **瞬态无效值保留上一帧**：`PageBattleMain.Loop`（RVA `0x2898` / VA `0x402898`）仅在 `playerValid` / `enemyValid` 为真时更新对应面板（`playerChanged && playerValid`、`enemyChanged && enemyValid`）；`PageBattleMove.Loop`（RVA `0x44EC` / VA `0x4044EC`）仅在 `(skillChanged || enemyChanged) && skillsValid && enemyValid` 时调用 `SetPlayerSkills`（RVA `0x4F6C` / VA `0x404F6C`），其中 `skillsValid = id1!=0 && id2!=0 && id3!=0 && id4!=0`。原版控件在门控关闭时保留上一次有效图像（XAML 初始为 `blank_left/right.png`）。重制版新增 `data::skill_multipliers_if_valid`、`App::refresh_display_cache` 及 `shown_player` / `shown_enemy` / `skill_mults` 缓存，停靠视图使用缓存并在绑定/解绑时重置；初始无历史仍为空白，与 XAML 默认一致。
  3. 同时复核确认：`SetPlayerBaseStats` 标签 bottom margin 为 `0.015h + k*0.035h`、条为 `0.02h + k*0.035h`（同排条比标签再低 `0.005h`），重制版 `ui.rs` 的 `row_bottom = y + h - label_margin*h` 与 `bar_y = row_bottom - 0.005h - bar_h` 正是这一对公式；`SetPlayerSkills` 的 `0.8w`、`0.23h` / `0.055h`、四个图标都用 `main_left.Width` 均沿用；`ReplaceEffectivenessImage`（RVA `0x51F8`）精确相等映射与 `PageOverworld.SetMinimapImage`（RVA `0x56E8`）补零/fallback 不变。

### 0.4 本轮 Deep 复核（重新打开 exe/DLL，逐函数读取并落实）

- 用 `core_target_open` 重新打开 `TPDP Battle Helper.exe`（target `t_cc53a30364a8`）与 `TPDP Battle Helper.dll`（target `t_86ef9e85a885`）。
- **exe 原生层**：`native_strings_find` 正则 `TPDP|hostfxr|Battle|flag|offset|window|rate|config|Settings|skill|puppet|map|dotnet|runtime|apphost` 命中 48 条（证据 `ev_072617c099298691d6543b6376dbfee9497a4ddee4f4d5a48869adcc0d5c1d1a`）。其中业务绑定名 `TPDP Battle Helper.dll` 位于 `.data` VA `0x140024180`（引用来自 `0x14000f378` / `FUN_14000f350`，证据 `ev_a5bcbd9e658db6e62e8b6b60595dea8dc2f091e1c654e85bfb06caa6dcd87792`）；`hostfxr.dll` 位于 VA `0x14001d0d0`（引用来自 `FUN_140001140`、`FUN_14000e3a0`、`FUN_14000ec60`、`FUN_14000f6b0`）；其余 46 条是 apphost / hostfxr 的运行库诊断、环境变量、注册表与 PE 版本/导入文本，没有 `battle_flag`、`AppSettings.toml`、面板数值等业务字符串。
- **逐函数读取引用这些字符串的原生函数**（`native_function_pseudocode`，Deep/Ghidra，全部等待返回）：
  - `FUN_14000f350`（`0x14000f350`，135 行，`ev_c3ade98785076edb8e3de9186f507b4f0792fb8111e58949d8a28796debd20e8`）：用 `MultiByteToWideChar(0xfde9, ...)` 把 `TPDP Battle Helper.dll` 转为 UTF-16，并用两段 32 字符常量 `c3ab8ff13720e8ad9047dd39466b3c89` / `74e592c2fa383d4a3960714caef0c4f2` 判断 apphost 是否绑定托管 DLL；无游戏逻辑。
  - `FUN_140001140`（`0x140001140`，85 行，`ev_f1223e7a10666c8b5536481bd06c56c169d3a2bae7ca1c58d5908cf74e1d7529`）：解析 `hostfxr.dll` 路径并调用 `FUN_14000be70` 加载；失败码 `0x80008082` / `0x80008083`。
  - `FUN_14000f6b0`（`0x14000f6b0`，432 行，`ev_4d1a0a38533ac390abfc0274548699ca6df6979fe89a3ca2ebd5ab5042f65583`）：apphost 主加载；解析自身路径、调用 `FUN_14000f350` / `FUN_140001140`，再用 `GetProcAddress` 转发 `hostfxr_main_startupinfo` / `hostfxr_main` / `hostfxr_main_bundle_startupinfo`。
  - `FUN_14000ec60`（`0x14000ec60`，283 行，`ev_5395e0022f4085f625eb1703f4f2742599f28e02c676f0975d370880ad65a065`）：从环境变量、注册表、默认安装位置查找 `hostfxr.dll`。
  - `FUN_14000e3a0`（`0x14000e3a0`，239 行，`ev_d4c6b0b79b9ec2327425816ef290676187f8b1a10e0062c6e72a9aab5ffa722b`）：在 fx resolver 目录挑选最新版本子目录并解析 `hostfxr.dll`。
  - 结论：exe 原生层只有 .NET apphost 启动链，没有窗口匹配、内存读取或面板规则；真实值、公式和规则全部在托管 DLL 的 IL 中。
- **托管 DLL**：`managed_members_list` 重新确认 20 类型 / 122 方法 / 118 个 IL 体 / 226 字段（`ev_08fd555815cd098a3f95fdb68e80aed68df7dd43e78d2480c864eb16f478d0ab`）；`managed_ilspy_decompile` 重新全量反编译 2,562 行（`ev_faba67cb77ec539644522c3b6f7d6eeec73625d67a56311eaa774b2b129c4091` 第 0–1999 行、`ev_3eed27b4cce1871db4fe149c3187fdfaa669580e2c37dfc4e5d36499772e0526` 第 2000–2561 行），并逐类型重读 `PageBattleMain` 683 行（`ev_00b0a974d5b4cbc24730065055a9384a84c4d2bd4231285cf02447541729578c`）、`PageBattleMove` 576 行（`ev_74ad3e6b4d45cf037bfac48da26aa3bd53c8d68a84053edd7a6fbc514f7bdcd6`）。方法地址仍为 §0.1 的 RVA / VA（VA = `0x400000 + RVA`）。
- **本轮改入构建的规则（`PageBattleMove.Loop` RVA `0x44EC` / VA `0x4044EC`）**：原版调用 `SetPlayerSkills`（RVA `0x4F6C` / VA `0x404F6C`）的门控是 `(num8 | flag5) & flag3 & flag2`，其中 `flag3 = id1!=0 && id2!=0 && id3!=0 && id4!=0`，`flag2` 只要求**敌方人形** `PuppetEntity.FindPuppet` 非空；它不要求我方人形有效。`PageBattleMain` / `PageBattleMove` 的左右面板各自独立更新（我方无效只跳过左栏属性/弱点/能力值，敌方无效只跳过右栏）。重制版 `ui.rs::draw_battle_sidebar` 之前只要本侧 `puppet == None` 就提前 `return`，会在我方暂时无效时把左栏技能 1/3 也一起隐藏；现已改为：本侧有效人形才绘制属性/弱点/能力值（`BattleMain` 能力值），`BattleMove` 的四个技能图标与倍率说明独立于本侧人形、始终按 `data::skill_multipliers_if_valid`（仅依赖四技能全非零 + 敌方有效）的缓存绘制，与 `SetPlayerSkills(puppetEntity2, ...)` 只传敌方人形一致。

### 0.5 本轮 Deep 复核（重新打开 exe/DLL、逐函数读取并核对构建）

- 用 `core_target_open` 重新打开主程序 `TPDP Battle Helper.exe`（target `t_cc53a30364a8`，sha256 `cc53a303...`）与 `TPDP Battle Helper.dll`（target `t_86ef9e85a885`，sha256 `86ef9e85...`）。
- **exe 原生字符串与引用**：`native_strings_find` 正则 `TPDP|Battle|Helper|hostfxr|battle_flag|AppSettings|windowName|MainWindow|ElementalType|Skill|Puppet|Settings|offset|refresh|titlebar|aspect|map_id|context_menu|error|fail|warning` 命中 **54** 条（`ev_8c6ed93f946dd39e08d733c8268d75d5bd1d887a30cccc44aea21131750219e9`）。其中 `TPDP Battle Helper.dll` 位于 `.data` VA `0x140024180`，引用来自 `0x14000f378`（`sub_14000f350`）；`hostfxr.dll` 位于 `.rdata` VA `0x14001d0d0`，引用来自 `sub_140001140`（`0x14000127c`）、`sub_14000e3a0`（`0x14000e876` / `0x14000ea7a`）、`sub_14000ec60`（`0x14000ecbd` / `0x14000f029`）、`sub_14000f6b0`（`0x14000faa4`）；`hostfxr_main` `0x14001d0c0`、`hostfxr_main_startupinfo` `0x14001d0a0`、`hostfxr_main_bundle_startupinfo` `0x14001d060`、`hostfxr_set_error_writer` `0x14001d080` 均引用自 `sub_14000f6b0`；其余是 apphost 诊断/环境变量/PE 导入与版本资源文本，没有 `battle_flag`、`AppSettings.toml` 或面板数值。
- **顺着引用用 `native_function_pseudocode` 读取 exe 原生函数（Deep/Ghidra，全部等待返回）**：
  - `FUN_14000f350`（`0x14000f350`，135 行，`ev_c3ade98785076edb8e3de9186f507b4f0792fb8111e58949d8a28796debd20e8`）：用 `MultiByteToWideChar(0xfde9, ...)` 把 `TPDP Battle Helper.dll` 转为 UTF-16，并比较两段 32 字符常量 `c3ab8ff13720e8ad9047dd39466b3c89` / `74e592c2fa383d4a3960714caef0c4f2` 判断 apphost 是否绑定托管 DLL；无游戏逻辑。
  - `FUN_140001140`（`0x140001140`，85 行，`ev_f1223e7a10666c8b5536481bd06c56c169d3a2bae7ca1c58d5908cf74e1d7529`）：解析 `hostfxr.dll` 路径并调用 `FUN_14000be70` 加载；失败码 `0x80008082` / `0x80008083`。
  - `FUN_14000f6b0`（`0x14000f6b0`，432 行，`ev_4d1a0a38533ac390abfc0274548699ca6df6979fe89a3ca2ebd5ab5042f65583`）：apphost 主加载；解析自身路径、调用 `FUN_14000f350` / `FUN_140001140`，再用 `GetProcAddress` 转发 `hostfxr_main_startupinfo` / `hostfxr_main` / `hostfxr_main_bundle_startupinfo`。
  - `FUN_14000ec60`（`0x14000ec60`，283 行，`ev_5395e0022f4085f625eb1703f4f2742599f28e02c676f0975d370880ad65a065`）：从环境变量、注册表、默认安装位置查找 `hostfxr.dll`。
  - `FUN_14000e3a0`（`0x14000e3a0`，239 行，`ev_d4c6b0b79b9ec2327425816ef290676187f8b1a10e0062c6e72a9aab5ffa722b`）：在 fx resolver 目录挑选最新版本子目录并解析 `hostfxr.dll`。
  - 结论：exe 原生层只有 .NET apphost 启动链，没有窗口匹配、内存读取或面板规则；真实值、公式和规则全部在托管 DLL 的 IL 中。
- **托管 DLL**：`native_strings_find` 对名称/设置/消息正则返回 0 条（`ev_e6995a4678adbb7dbb97e934a56ca3d2db3af2cc0b9d99bc19fe865ff345028a`，数据段限制；托管字符串在 `.text` 的 `#US/#Strings` 堆）；`native_function_pseudocode` 对入口 `0x410A82` 给出 `_CorExeMain()`（`ev_472372bcb00ec72204ea6106a10cdc31021207d89866a811717c0fc83b6b9169`）。`managed_members_list` 确认 **20 类型 / 122 方法 / 118 个 IL 体 / 226 字段**（`ev_aab316e707d399fde4f4836756aa10574397c74ed0323679a528e5c8d66754d4`）；`managed_ilspy_decompile` 全量反编译 **2,562 行**（`ev_2c27d7d8ec017dfb5fcff7647f344f2543b248e068189261053158d3d693bdfd`），并逐类型重读 `PageBattleMain` **683 行**（`ev_38e60438ef773484b146fe2af16e6b83ce688d77941fc46a3748c8d3c477073b`）、`PageBattleMove` **576 行**（`ev_cced5b72a77a4dc94c772c4bb8c8ed7a216acadb09efbb0b4ec9673e40c26718`）、`PageOverworld` **123 行**（`ev_bcfe036429828034969be3a6e2a784bd12e20b1a73af58ad722567e19386a437`）。方法地址仍为 §0.1 的 RVA / VA（VA = `0x400000 + RVA`）。
- **逐条核对并落实的数值 / 公式 / 规则**：

| 项 | 反编译得到的真实值/公式 | 原版方法地址（RVA / VA） | 构建中的使用位置 |
|---|---|---|---|
| 配置默认值 | `game_title` 3 项（`TPDP Shard of Dreams`、`TPDP v1.`、`幻想人形演舞 -梦之碎片-`）；`window_aspect_ratio = 16:9` → `1.7777777777777777`；`titlebar_height = 40`；`window_width_offset = 16`；`reposition_refresh_rate = 30`；`content_refresh_rate = 30` | `App.LoadSettings` `0x20B4` / `0x4020B4` | `data.rs::Settings::default/load` |
| 6 个内存地址默认值 | `0x93C0DF` / `0x93C164` / `0x9969BC` / `0xC59FDB` / `0xC5A510` / `0xC59FED`（十进制 `9683167` / `9683300` / `10054076` / `12951515` / `12952848` / `12951533`） | `GameHook..cctor` `0x2530` / `0x402530`；`App.LoadSettings` `0x20B4` | `data.rs::Settings::default/load` |
| 刷新节流 | `(double)(1000 / App.*_REFRESH_RATE)`，C# long 整数除法；30 Hz → `1000 / 30 = 33 ms`（非 33.333 ms），`LastTime = now - now % interval` | `MainWindow.Reposition` `0x25F0`；`PageOverworld/PageBattleMain/PageBattleMove.Loop` `0x5628` / `0x2898` / `0x44EC` | `data.rs::refresh_interval_secs`；`main.rs::update` |
| 窗口匹配 | `MainWindowTitle.IndexOf(configured_title) == 0`（前缀匹配）；`OpenProcess(1040u, true, pid)`；`ReadAddress` 读小端字节，`startAdress + address` 截断 32 位；`FindGameBounds` 宽 `right-left`、高 `bottom-top` | `GameHook.Init` `0x232C`；`FindGameBounds` `0x2470`；`ReadAddress` `0x24DC` | `win.rs::likely_game_title/open_process/get_window_rect`；`game.rs::read_real` |
| 页面规则 | `battle_flag != 0 && context_menu != 2` → 战斗；`battle_flag != 0 && context_menu == 2` → 技能；否则野外。真正切页时 `LastRepositionTime = 0.0`（下一帧立即重新贴靠） | `MainWindow.ScreenTransition` `0x2704` / `0x402704` | `game.rs::GameSnapshot::page`；**本轮改入**：`main.rs::tick_content_now` 在自动切页时重置 `self.last_reposition = 0.0` |
| 贴靠几何 | `content_h = max(game_h - 40, 0)`；`overlay_w = (int)(content_h * 16/9)`；`side = max((overlay_w - game_w) / 2, 0)`；`helper = (game_x - side, game_y, overlay_w, game_h)`；`page.w = max(overlay_w - 16, 0)`；`page.h = main_left.h = main_right.h = content_h`；`main_left.w = main_right.w = side` | `MainWindow.Reposition` `0x25F0` / `0x4025F0` | `game.rs::compute_content_height / compute_overlay_rect / compute_side / compute_page_width`；`main.rs::draw_docked`（960×760 → 720 / 1280 / 160 / 1264） |
| 17 属性相克 | 17 个属性 id 0–16；单属性倍率 `2.0 / 0.5 / 0.0 / 1.0`（弱/抵抗/免疫/普通，按弱→抵抗→免疫顺序判断）；双属性倍率 = 两个单属性倍率相乘（可得到 `0, 0.25, 0.5, 1, 2, 4`） | `ElementalType.Init` `0x58AC`；`AttackMultiplierAgainst` `0x5FF4` / `0x6054` | `data.rs::Element::weak_to/resistant_to/immune_to/attack_multiplier_against` |
| 弱点分类 | 超弱 = 双属性 `WeakTo` 交集；弱 = 排除对方弱/抵抗后的并集（不排除免疫）；抵抗 = 排除对方弱/抵抗后的并集；强抵抗 = 双属性 `ResistantTo` 交集；免疫 = 双属性 `ImmuneTo` 并集去重；全部按 `Id` 升序 | `StyleDexEntry.IsSuperWeakTo/IsWeakTo/IsResistantTo/IsSuperResistantTo/IsImmuneTo` `0x6CC0` / `0x6D30` / `0x6E20` / `0x6F10` / `0x6F80`；`ElementalTypeComparer.Compare` `0x6FF0` | `data.rs::StyleEntry::super_weak_to/weak_to/resistant_to/super_resistant_to/immune_to` |
| 能力值条 | 归一化分母 `HP 250 / FAtk 165 / FDef 205 / SAtk 165 / SDef 205 / Spd 205`，`n = value / denom` 不 clamp；条宽 `0.5w * n`、高 `0.02h`、`Margin.Left = 0.45w`；颜色 `R=(byte)(255*(1-n))`、`G=(byte)(255*n)`、`B=(byte)(64*n)`（.NET unchecked，向零截断取低 8 位）；标签 bottom margin 从 `0.015h` 起每排 `+0.035h`（HP 最高 `0.19h`），条比同排标签再低 `0.005h` | `PageBattleMain.SetPlayerBaseStats` `0x322C` / `0x40322C`；`SetEnemyBaseStats` `0x397C` / `0x40397C` | `data.rs::STAT_DENOM_* / stat_normalised / stat_bar_rgb`；`ui.rs::draw_battle_sidebar` |
| 技能倍率图标 | 4 个技能 id 全非零且敌方人形有效才调用 `SetPlayerSkills`（门控 `(skillChanged\|\|enemyChanged) && skillsValid && enemyValid`），否则保留上一帧图标；倍率仅对 `FOCUS/SPREAD` 计算；`ReplaceEffectivenessImage` 对 `0/0.25/0.5/1/2/4` 精确相等匹配，其余 `blank`；图标宽 `0.8w`、高宽比 `0.5`、上排 bottom `0.23h`、下排 bottom `0.055h`；左栏技能 1/3 贴游戏侧右对齐（`x+0.2w`）、右栏 2/4 左对齐（`x`） | `PageBattleMove.Loop` `0x44EC`；`ReadU16` `0x47F8`；`SetPlayerSkills` `0x4F6C` / `0x404F6C`；`ReplaceEffectivenessImage` `0x51F8` / `0x4051F8` | `data.rs::skill_multipliers_if_valid / skill_multiplier / multiplier_icon_key / multiplier_label`；`main.rs::refresh_display_cache`；`ui.rs::draw_battle_sidebar` |
| 野外地图 | 地图编号十进制补零到 3 位；文件 `Content/Map/Map{text}.png`，不存在时 `Resources/UI/map_unknown.png`；缩略图宽 `0.85w`、top margin `0.02h` | `PageOverworld.Loop` `0x5628`；`SetMinimapImage` `0x56E8` / `0x4056E8` | `data.rs::map_id_text`；`ui.rs::draw_minimap` |
| 侧栏控件比例 | 属性图标宽 `0.6w`、top `0.02h`（type1）/ `0.1h`（type2）、贴游戏侧 margin `0.1w`；弱点面板 top `0.2h`；弱点图标宽 `0.25w`、左 margin `0.05w`、面板/标签横向 margin `0.04w`；能力值标签宽 `0.4w`、左 margin `0.05w` | `SetPlayerTypes/SetEnemyTypes` `0x2ADC`/`0x2C60`/`0x481C`/`0x49A0`；`SetPlayerWeaknesses/SetEnemyWeaknesses` `0x2DE4`/`0x2F50`/`0x4B24`/`0x4C90`；`PopulateResistanceImages` `0x30BC`/`0x4DFC` | `ui.rs::draw_battle_sidebar` |

- **本轮构建改动**：把 `MainWindow.ScreenTransition`（RVA `0x2704`）在真正切换页面时执行的 `LastRepositionTime = 0.0` 落实到重制版自动切页路径（`main.rs::tick_content_now` 的演示与真实目标两个分支），页面切换后的下一次更新立即重新贴靠，而不是等 33 ms 节流。其余数值/公式/规则经本轮重新反编译逐项核对已与构建一致。

---

## 1. 配置（`Config/AppSettings.toml`）与启动逻辑

| 项 | 值 | 单位 | 来源 |
|---|---|---|---|
| `game_title` | `TPDP Shard of Dreams`、`TPDP v1.`、`幻想人形演舞 -梦之碎片-` | 文本 | `Config/AppSettings.toml [MAIN]`；`App.LoadSettings`（RVA `0x20B4` / VA `0x4020B4`）读取 `MAIN.game_title` 数组 |
| `window_aspect_ratio` | `16:9` → `ASPECT_RATIO = double.Parse("16") / double.Parse("9") = 1.7777777777777777` | 比例 | 同上；`LoadSettings` 按 `:` 分割后相除 |
| `titlebar_height` | `40` | px | 同上；`App.TITLEBAR_HEIGHT` |
| `window_width_offset` | `16` | px | 同上；`App.WINDOW_WIDTH_OFFSET` |
| `reposition_refresh_rate` | `30` | Hz | `Config/AppSettings.toml [REFRESH_RATE]`；`App.REPOSITION_REFRESH_RATE` |
| `content_refresh_rate` | `30` | Hz | 同上；`App.CONTENT_REFRESH_RATE` |
| 自动重连/退出检查定时器 | `3.0` | 秒 | `App.OnStartup`（RVA `0x2050` / VA `0x402050`）：`new DispatcherTimer { Interval = TimeSpan.FromSeconds(3.0) }` |

**刷新节流公式（原版是整数除法）：**

原版 `MainWindow.Reposition`（RVA `0x25F0`）与 `PageOverworld/PageBattleMain/PageBattleMove.Loop`（`0x5628` / `0x2898` / `0x44EC`）都使用：

```
interval_ms = (double)(1000 / App.*_REFRESH_RATE)   // C# long 整数除法
```

`REFRESH_RATE = 30` 时 `1000 / 30 = 33`（整数除法），实际节流周期是 **33 ms**（约 30.3 次/秒），而不是 33.333 ms。`Last*Time = now - now % interval_ms`。重制版 `data::refresh_interval_secs(rate)`（`app/src/data.rs`）按同一整数公式实现，并在 `main.rs` 的 `update()` 中同时用于内容刷新和重新定位。证据：`ev_8ac789b4a1af80627866dc9cd009cdcce8c260bfafcb126ff3cbdf2465255f32`（`MainWindow.Reposition` IL 中 `ldc.i4 1000; conv.i8; ldsfld REPOSITION_REFRESH_RATE; div; conv.r8`）、`ev_8ac789...` 同文件；`App.LoadSettings`/`OnStartup` 见 `ev_ffe01dc945e88efdbcf25554030e22c121073e2c5791cfc6cd2554327b8255dc`。

**游戏窗口匹配规则（`GameHook.Init`，RVA `0x232C` / VA `0x40232C`）：**

原版枚举 `Process.GetProcesses()`，取每个进程的 `MainWindowTitle`；标题非空时依次比较 `windowNames`，条件为 `mainWindowTitle.IndexOf(windowName) == 0`，即**配置标题必须是窗口标题的前缀**。命中后打开进程并把游戏窗口 `MoveWindow` 到 `(0,0,FindGameBounds().Width,FindGameBounds().Height)`，`bRepaint = true`。

重制版按用户要求改为**手动匹配**：列出可见顶层窗口，用户选中后点击「绑定所选窗口」；「推荐游戏」标记沿用上述**前缀匹配**规则（`win.rs::likely_game_title`；同时保留按进程名 `sod_extended.exe` / `SOD-Extended-CN-Final.exe` 的辅助提示，`estimated`）。重制版不移动游戏窗口，改为把自己的窗口贴到游戏窗口周围。

**启动/自动重连（`App.OnStartup` RVA `0x2050`、回调 `<OnStartup>b__7_0` RVA `0x22E4`）：**

原版顺序：`LoadSettings()` → `ElementalType.Init()` → `SkillDex.Init()` → `PuppetDex.Init()` → `GameHook.Init(GAME_TITLES)`；定时器每 `3.0` 秒执行：`wasRunning = _gameWasRunning; GameHook.Init(GAME_TITLES); isHooked = GameHook.IsHooked; if (wasRunning && !isHooked) Application.Current.Shutdown(); else _gameWasRunning = isHooked;`。

重制版保留 30 Hz 刷新与启动加载顺序；**不自动扫描进程**；绑定的窗口关闭/进程退出后自动解除绑定回到选择界面，而不是退出程序（`estimated`，见 §8.2）。

---

## 2. 游戏内存地址（`Config/AppSettings.toml [ADDRESSES]`）

原版 `GameHook` 静态字段默认值（`.cctor` RVA `0x2530` / VA `0x402530`）与配置一致；`App.LoadSettings`（RVA `0x20B4` / VA `0x4020B4`）在 `ADDRESSES` 表存在时用 `Convert.ToUInt32` 覆盖这 6 项：

| 键 | TOML 字面量 | 十进制 | 类型/长度 | 含义 | 地址来源 |
|---|---|---|---|---|---|
| `battle_flag` | `0x93C0DF` | `9683167` | u8 ×1 | 0 = 非战斗，非 0 = 战斗中 | `AppSettings.toml [ADDRESSES]`；`GameHook.AddrBattleFlag`（`0x20B4` 设置，`0x2530` 默认） |
| `battle_context_menu` | `0x93C164` | `9683300` | u8 ×1 | 2 = 技能菜单，10–19 = 指令菜单（原 README） | 同上；`ScreenTransition`（RVA `0x2704`）只判断 `== 2` |
| `map_id` | `0x9969BC` | `10054076` | u16 LE ×2 | 野外地图 id | 同上 |
| `player_puppet` | `0xC59FDB` | `12951515` | u16 LE ×2 + u8 ×1（`+2` 为样式字节） | 我方出战人形 id 与样式 | 同上 |
| `enemy_puppet` | `0xC5A510` | `12952848` | u16 LE ×2 + u8 ×1（`+2` 为样式字节） | 敌方出战人形 id 与样式 | 同上 |
| `player_skills` | `0xC59FED` | `12951533` | 4 × u16 LE（8 字节） | 我方 4 个技能 id | 同上 |

**读取规则（`GameHook.ReadAddress` RVA `0x24DC` / VA `0x4024DC`）：**

- 原版：`if (!gameHandle.HasValue) return new byte[length];` 否则分配 `byte[length]`，调用 `Kernel32.ReadProcessMemory(gameHandle.Value, (int)(startAdress + address), array, array.Length, ref bytesRead)`。IL 确认地址计算后会 `conv.i4` 再 `conv.i`（截断到 32 位），这对 32 位的游戏进程（模块基址低于 4 GiB）是正确的；重制版使用 `base.wrapping_add(offset as usize)` 的完整 64 位地址，对 32/64 位进程都对等。
- 字节序：`array[0] + array[1] * 256`（小端 u16）。
- `OpenProcess` 访问权限：`1040` 十进制 = `0x410`（`PROCESS_QUERY_INFORMATION | PROCESS_VM_READ`）；原版 `GameHook.Init`（RVA `0x232C`）调用 `OpenProcess(1040u, bInheritHandle: true, process.Id)`；`Kernel32.OpenProcess` 包装方法 RVA `0x5877`，P/Invoke 导入 token `0x06000030`。重制版 `win::GAME_PROCESS_ACCESS = 0x0410`、`win::open_process(pid, 0x410)`（`bInheritHandle = 0`，等效）。
- 主模块基址：原版取 `process.MainModule.BaseAddress`；重制版用 `K32EnumProcessModules` + `K32GetModuleInformation` 取第一个模块基址。
- 原版 `GameHook.FindGameBounds`（RVA `0x2470` / VA `0x402470`）：`GetWindowRect(handle, out Rectangle rect)`（`RECT` 被按 `(X=left,Y=top,Width=right,Height=bottom)` 接收），返回 `new Rectangle(rect.Left, rect.Top, rect.Width - rect.Left, rect.Height - rect.Top)`；即宽 `right-left`、高 `bottom-top`。重制版 `win::get_window_rect` 用 `RECT` 做同样减法。
- 地址读取分布：`PageBattleMain.Loop`（RVA `0x2898`）和 `PageBattleMove.Loop`（RVA `0x44EC`）读 `AddrPlayerPuppet` 2 字节 + `AddrPlayerPuppet+2` 1 字节，读 `AddrEnemyPuppet` 2 字节 + `AddrEnemyPuppet+2` 1 字节；`PageBattleMove` 还读 `AddrPlayerSkills + 0/2/4/6` 四个 u16（`ReadU16` RVA `0x47F8`）；`PageOverworld.Loop`（RVA `0x5628`）读 `AddrMapId` 2 字节。重制版 `game::read_real` 一次读取 3 字节/8 字节再按小端拆分，总 6 项都成功才 `memory_ok = true`；读取失败仍可跟随窗口位置（`estimated` 行为）。
- 人形查找：`PuppetEntity.FindPuppet(ushort puppetId, byte styleIdx)`（RVA `0x62C4` / VA `0x4062C4`）先查 `PuppetDex.PuppetList[puppetId]`，再查 `StyleList[styleIdx]`，任一不存在返回 `null`。

---

## 3. 页面切换规则（`MainWindow.ScreenTransition` RVA `0x2704` / VA `0x402704`）

原版方法每次读取 `ReadAddress(AddrBattleFlag, 1)[0]` 与 `ReadAddress(AddrBattleContextMenu, 1)[0]`，然后：

| 条件 | 页面 | 原版页面类 | 显示内容 |
|---|---|---|---|
| `battle_flag == 0` | 野外 | `PageOverworld` | 右侧地图缩略图 + 3 位地图编号 |
| `battle_flag != 0 && battle_context_menu != 2` | 战斗 | `PageBattleMain` | 双方属性图标、弱点/抗性/免疫分类、能力值条 |
| `battle_flag != 0 && battle_context_menu == 2` | 技能 | `PageBattleMove` | 双方属性/弱点分类 + 4 个技能倍率图标 |

原版实现细节：只有当 `page` 的运行时类型不是目标页面时才替换 `frame.Content`、重置 `LastRepositionTime = 0`、把目标页面 `Active = true` 并返回 `true`；已经在目标页面时返回 `false`。各页面 `Loop` 的节流间隔是 `(double)(1000 / CONTENT_REFRESH_RATE)`（30 Hz → 33 ms，RVA 见 §0.1）。重制版 `main.rs::tick_content_now` 在自动切页时同步重置 `last_reposition = 0.0`，使下一次更新立即重新贴靠（本轮按 `ScreenTransition` RVA `0x2704` 落实）。

来源：`MainWindow.ScreenTransition`（RVA `0x2704`，`ev_8ac789b4...`）；重制版 `game::GameSnapshot::page()` 与之一致（`app/src/game.rs`，有单元测试 `page_rules_match_screen_transition`）。

**重制版新增（`estimated`）：** 「自动跟随」开关打开时，由上述规则自动切页；关闭时停在当前页，点击左侧边栏的「野外 / 战斗 / 技能」按钮手动切页。绑定后游戏窗口最小化时助手跟随最小化、恢复时恢复显示。

---

## 4. 窗口贴靠几何（`MainWindow.Reposition` RVA `0x25F0` / VA `0x4025F0`）

设游戏窗口外框（`GetWindowRect` 得到的 `currentBounds`）为 `(Left, Top, Width, Height)`：

```
content_h   = max(Height - TITLEBAR_HEIGHT, 0)                 // num，TITLEBAR_HEIGHT = 40
overlay_w   = (int)(content_h * ASPECT_RATIO)                   // num2，(int) 向零截断；16:9
side_margin = max((overlay_w - Width) / 2, 0)                   // num3，C# int 除法向零截断
helper.x    = Left - side_margin
helper.y    = Top
helper.w    = overlay_w
helper.h    = Height
page.w      = max(overlay_w - WINDOW_WIDTH_OFFSET, 0)           // -16
page.h      = content_h
main_left.w = side_margin ; main_left.h = content_h
main_right.w= side_margin ; main_right.h= content_h
```

IL 确认（`ev_8ac789b4a1af80627866dc9cd009cdcce8c260bfafcb126ff3cbdf2465255f32`）：`Height - TITLEBAR_HEIGHT` → `Math.Max(...,0)`，乘以 `ASPECT_RATIO` 后 `conv.i4`；`(num2 - Width) / 2` 为整数除法再 `Math.Max(...,0)`；`page.Width = Math.Max(num2 - WINDOW_WIDTH_OFFSET, 0)`。

- 典型值：游戏窗口 960×760（含 40 px 标题栏，4:3 画面）→ `content_h=720`、`overlay_w=1280`、`side_margin=160`、`page.w = 1264`、`page.h = 720`、`main_left/right.h = 720`；助手窗口 1280×760，顶部 40 px 为窗口标题栏/非客户区，左右各 160 px、高 720 的侧栏，中央 `page.w - 2*side = 944 px`（对应游戏窗口内的客户区宽度），左右各 8 px 为非客户区偏移。重制版 `game::compute_content_height` 与 `main.rs::draw_docked` 现在严格按 `page.h/sidebar.h = max(game_h - titlebar_height, 0)` 排布页面（顶部 40 px 作无边框控制条区域），不再把 760 px 整窗高当作侧栏内容高。
- 原版 `Init` 还调用 `MoveWindow(game_hwnd, 0, 0, width, height, true)` 把游戏窗口移到 `(0,0)`；重制版**不移动游戏窗口**，只把自己的窗口贴到游戏窗口周围（`estimated` 的差异）。
- 重制版在自动跟随时用 `SetWindowPos(hwnd, game_hwnd, ...)` 把自己的窗口插到游戏窗口下方（`WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`，无边框），中心被游戏窗口覆盖，侧栏留在游戏左右两侧。原版是否透明/置顶无法从反编译确认（见 §9）。
- 重制版 `game::compute_overlay_rect` / `compute_side` / `compute_page_width` 与上述公式一致（单元测试 `overlay_geometry_matches_960x760_game` 验证 `x=-60,y=50,w=1280,h=760`、`side=160`、`page_w=1264`）；`main.rs::draw_docked` 用 `window_width_offset`（16 px，按窗口缩放比例）在左右各内缩 8 px 还原 `page.w` 与中央宽度，见 §8.2。

来源：`MainWindow.Reposition` RVA `0x25F0`；`GameHook.Init` / `FindGameBounds` RVA `0x232C` / `0x2470`；`App.LoadSettings` RVA `0x20B4`；`PageBattleMain/PageBattleMove/PageOverworld.Loop` RVA `0x2898` / `0x44EC` / `0x5628`。证据：`ev_8ac789b4...`、`ev_7a928d8211b1c5f356261b5c2a9b906018da8683d08b979f1dd433e754b00f56`（GameHook）、`ev_ffe01dc9...`（App）、`ev_15a8e0f3...`（PageBattleMain）、`ev_365c7342...`（PageBattleMove）、`ev_f784fd4b...`（PageOverworld）。

### 4.1 重制版窗口跟随修复（问题 1，estimated）

旧构建的 `win::find_own_window()` 枚举本进程顶层窗口时只排除了「不可见且标题为空」的窗口。NVIDIA OpenGL 驱动在本进程创建的隐藏 `NVOpenGLPbuffer` 窗口（标题 `__wglDummyWindowFodder`）因此被当成了助手主窗口；旧构建的 `make_borderless`、`SetWindowPos`、`set_docked_exstyle` 全部作用在这个隐藏窗口上，真正可见的 miniquad 主窗口（窗口类 `MINIQUADAPP`）一直停在屏幕中央 1280×760，所以表现为「不会根据游戏调整工具窗口大小、窗口跟随没用」。本次已用 `core_evidence_show`/原版源码和本机 Win32 实测确认了这一点。

修复后的规则（`win.rs::find_own_window`、`game.rs::compute_layout`、`main.rs::apply_overlay_now`）：

- 只考虑同进程、`IsWindowVisible` 为真、标题非空的顶层窗口，优先类名 `MINIQUADAPP`，并排除 `NVOpenGLPbuffer` / `IME` / `MSCTFIME UI` 与 `WS_EX_TOOLWINDOW` 窗口。
- `window_conf` 中设置 `window_resizable = true`；跟随用只针对自身 HWND 的 `SetWindowPos`（`SWP_NOZORDER | SWP_NOACTIVATE | SWP_SHOWWINDOW`）移动/缩放；`--self-test` 用 `GetWindowRect`、`screen_width()/screen_height()` 和 `window_class_name()` 三重校验真实窗口。
- 重制版窗口无边框，因此在窗口顶部保留原版 `TITLEBAR_HEIGHT = 40 px` 作为标题栏/控制条区；页面与左右侧栏从 `y = 40 px` 开始、高 `max(game_h - 40, 0)`（960×760 → 720 px），与 `MainWindow.Reposition` 的 `page.Height = num`、`main_left.Height = main_right.Height = num` 一致（`draw_docked` 以 `titlebar_height * scale` 计算 `page_y/page_h`）；手动模式的 22 px 页面标签条位于页面顶部。
- 普通游戏窗口继续严格使用 §4 的原版 `MainWindow.Reposition` 公式；当原公式 `side_margin < 40 px`（例如 16:9 最大化 / 全屏游戏窗口，侧栏会被完全盖住）时，切换为紧凑双栏面板：每栏宽 `clamp(round(0.16 * screen_w), 150, 280)`、高 `clamp(game_h, 320, screen_h)`，优先放游戏右侧、其次左侧、否则屏幕右缘；窗口以 `HWND_TOPMOST + WS_EX_NOACTIVATE` 置顶显示，不抢游戏焦点（`estimated`，重制版新增回退布局）。
- 普通贴合模式由每次 33 ms 的位置刷新节拍（`App::enforce_zorder`，在 UI 线程上、与自动跟随开关是否开启无关）检查可见窗口的 z-order：若上方最近可见窗口不是游戏窗口，就调用 `SetWindowPos(own, game_hwnd, 0,0,0,0, SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE)` 把助手直接插到游戏窗口正下方；稳态下只做 `GetWindow(own)` / `IsWindowVisible(game)` 查询，不做跨进程写入，也不像旧版那样每帧引用游戏 HWND。最小化跟随恢复使用 `SW_SHOWNOACTIVATE`（原 `SW_RESTORE` 会激活窗口抢焦点）。
- 原版 CN-Fixed 源码树 `TPDP_SoD_CN_Final\TPDP-Battle-Helper.CN-Fixed-src` 的 `MainWindow.xaml` 只有一个 `Frame`，`PageBattleMain.xaml` 页面背景是 64×64 平铺蓝色、左右 `Grid Width="160"`，印证了原版是「不透明助手窗口放在游戏后方、只露出左右侧栏」的用法；本次不改动原版这一比例布局。

---

## 5. 属性相克表（17 属性，`ElementalType.Init` RVA `0x58AC` / VA `0x4058AC`）

属性 id（0–16）与中文名/图标（`Resources/Types/type_{key}.png`，尺寸 128×68）：

| id | 英文名（`Name`） | 中文 | 图标文件 |
|---|---|---|---|
| 0 | `Dream` | 梦 | `type_dream.png` |
| 1 | `Void` | 无 | `type_void.png` |
| 2 | `Fire` | 火 | `type_fire.png` |
| 3 | `Water` | 水 | `type_water.png` |
| 4 | `Nature` | 自然 | `type_nature.png` |
| 5 | `Earth` | 大地 | `type_earth.png` |
| 6 | `Steel` | 钢铁 | `type_steel.png` |
| 7 | `Wind` | 风 | `type_wind.png` |
| 8 | `Electric` | 雷 | `type_electric.png` |
| 9 | `Light` | 光 | `type_light.png` |
| 10 | `Dark` | 暗 | `type_dark.png` |
| 11 | `Nether` | 冥 | `type_nether.png` |
| 12 | `Poison` | 毒 | `type_poison.png` |
| 13 | `Fighting` | 格斗 | `type_fighting.png` |
| 14 | `Illusion` | 幻 | `type_illusion.png` |
| 15 | `Sound` | 音 | `type_sound.png` |
| 16 | `Warped` | 歪 | `type_warped.png` |

来源：`ElementalType.Init` RVA `0x58AC`，`.cctor` RVA `0x6088`（`ev_74fa53c2caa6482d1958362c1f84bb0ba483e6c8c90181d127b538a657fd527f`）；中文名对应 CN-Fixed 资源图标上的汉字。

### 5.1 防御表（每个防御属性受到的倍率；`ElementalType.Init` 赋值）

| 属性 | 弱（×2，`WeakTo`） | 抵抗（×0.5，`ResistantTo`） | 免疫（×0，`ImmuneTo`） |
|---|---|---|---|
| 梦 Dream | — | — | — |
| 无 Void | 暗 | — | 幻 |
| 火 Fire | 水、大地 | 火、自然、钢铁 | — |
| 水 Water | 自然、雷、毒 | 火、水、钢铁、光 | — |
| 自然 Nature | 火、钢铁、毒 | 水、自然、大地、雷、光 | — |
| 大地 Earth | 水、自然、格斗 | 火、毒 | 雷 |
| 钢铁 Steel | 火、大地、格斗、歪 | 钢铁、风、幻 | 毒 |
| 风 Wind | 钢铁、雷、歪 | 自然、格斗、音 | 大地 |
| 雷 Electric | 大地 | 风、雷 | — |
| 光 Light | 暗、幻 | 无、雷、光、冥、音 | — |
| 暗 Dark | 钢铁、光、格斗 | 无、暗、歪 | — |
| 冥 Nether | 光、暗、冥 | 毒、幻 | 格斗 |
| 毒 Poison | 大地、风 | 自然、毒、格斗、歪 | — |
| 格斗 Fighting | 风、音 | 大地、暗、歪 | — |
| 幻 Illusion | 幻、音、歪 | 光、暗、格斗 | 无 |
| 音 Sound | 风、雷 | 水、冥、音 | — |
| 歪 Warped | 毒、格斗、音 | 钢铁、歪 | 风 |

### 5.2 攻击倍率公式（`ElementalType.AttackMultiplierAgainst` RVA `0x5FF4` / `0x6054`）

原版单属性方法（`0x5FF4`）先由 `OffensivelyIsStrongAgainst`（`0x5F1C`）、`OffensivelyIsIneffectiveAgainst`（`0x5F64`）、`OffensivelyIsUselessAgainst`（`0x5FAC`）扫描所有防御属性，语义等价于对 `def`：

```
if att ∈ def.WeakTo     -> 2.0
elif att ∈ def.ResistantTo -> 0.5
elif att ∈ def.ImmuneTo   -> 0.0
else                       -> 1.0
```

双属性方法（`0x6054`）：`num = 1.0; if type1 != null num *= m(att,type1); if type2 != null num *= m(att,type2); return num;`，所以可能结果：`0, 0.25, 0.5, 1, 2, 4`。重制版 `Element::attack_multiplier_against_type` / `attack_multiplier_against` 与之一致，并有单元测试覆盖（`data.rs::tests::type_chart_matches_samples`）。

### 5.3 弱点/抗性分类算法（`StyleDexEntry`，RVA `0x6CC0`～`0x6F80`）

`StyleDexEntry` 从 `Puppets.xml` 每个 `<style>` 解析 `type1`（必需）、`type2`（可空，未知/缺失为 `null`）、`ability1/2`、`baseStats`（构造器 RVA `0x6BBC` / VA `0x406BBC`）。`PuppetDexEntry` 构造器 RVA `0x69BC` 用十进制 `byte.Parse` 读 `<style id>`，用属性 `name` 读样式名；`PuppetDex.Init`（RVA `0x68E4`）按 **十六进制** `Convert.ToInt16(id, 16)` 建 `PuppetList`。

对双属性（`type1`，可空 `type2`；方法地址 `0x6CC0` / `0x6D30` / `0x6E20` / `0x6F10` / `0x6F80`）：

- **超弱（×4）** `IsSuperWeakTo`（`0x6CC0`）：`type1.WeakTo ∩ type2.WeakTo`（`type2==null` 时 `type2.WeakTo` 视为空）。
- **弱（×2）** `IsWeakTo`（`0x6D30`）：
  1. 遍历 `type1.WeakTo`，保留不在 `type2.WeakTo` 且不在 `type2.ResistantTo` 的属性；
  2. 遍历 `type2.WeakTo`，保留不在 `type1.WeakTo`、不在 `type1.ResistantTo` 且不在第 1 步结果中的属性；
  3. 按 `ElementalTypeComparer`（`0x6FF0`，比较 `Id` 升序）排序。
  - 注意：原版算法**没有排除免疫属性**（例如 无/幻 的 Reimu 通常形态会把「幻」同时列在弱与免疫中）；重制版严格复刻（`data.rs::StyleEntry::weak_to`）。
- **抵抗（×0.5）** `IsResistantTo`（`0x6E20`）：遍历 `type1.ResistantTo` 排除 `type2.WeakTo` / `type2.ResistantTo` 后加入；再遍历 `type2.ResistantTo` 排除 `type1.WeakTo` / `type1.ResistantTo` 且不在已加入结果中的属性；按 `Id` 升序。
- **强抵抗（×0.25）** `IsSuperResistantTo`（`0x6F10`）：`type1.ResistantTo ∩ type2.ResistantTo`；按 `Id` 升序。
- **免疫（×0）** `IsImmuneTo`（`0x6F80`）：`type1.ImmuneTo` 并入 `type2.ImmuneTo`（去重）；按 `Id` 升序。

单属性时 `type2 = null`，上述 `type2` 集合为空集。重制版 `data.rs::StyleEntry` 五个方法与算法一致；`ElementalTypeComparer` 的 `Compare`（`0x6FF0`）与 `SkillCategoryComparer`（`0x700B`）均按 `Id` 升序。

---

## 6. 能力值条（`PageBattleMain.SetPlayerBaseStats` RVA `0x322C` / VA `0x40322C`，`SetEnemyBaseStats` RVA `0x397C` / VA `0x40397C`）

| 能力 | 中文标签 | 归一化分母 | 标签 bottom margin | 条 bottom margin | 条颜色索引 |
|---|---|---|---|---|---|
| HP | 生命 | `250` | `0.19h` | `0.195h` | 粉 |
| FAtk | 集弹 | `165` | `0.155h` | `0.16h` | 红 |
| FDef | 集防 | `205` | `0.12h` | `0.125h` | 蓝 |
| SAtk | 散弹 | `165` | `0.085h` | `0.09h` | 紫 |
| SDef | 散防 | `205` | `0.05h` | `0.055h` | 橙 |
| Spd | 速度 | `205` | `0.015h` | `0.02h` | 绿 |

原版代码（`h = main_left.Height = main_right.Height = content_h`，`w = main_left.Width = main_right.Width = side_margin`）：

```
n          = baseStat / denominator          // HP/250, FAtk/165, FDef/205, SAtk/165, SDef/205, Spd/205
label.Width = 0.4 * w ; label.Margin.Left = 0.05 * w
bar.Width   = 0.5 * w * n
bar.Height  = 0.02 * h
bar.Margin.Left = 0.45 * w
R = (byte)(255.0 * (1.0 - n))
G = (byte)(255.0 * n)
B = (byte)(64.0 * n)
```

- 原版标签图片依次为 `stat_hp.png` / `stat_fatk.png` / `stat_fdef.png` / `stat_satk.png` / `stat_sdef.png` / `stat_speed.png`（英文标签）；条为 `System.Windows.Shapes.Rectangle`，颜色用 `SolidColorBrush(Color.FromRgb((byte)(...), ...))`。
- 统计值来源：`PuppetStats` 构造器 RVA `0x6378` / VA `0x406378` 从 `Puppets.xml` 的 `<baseStats>` 读取 `HP/FAtk/FDef/SAtk/SDef/Spd` 六个 `int`。
- 重制版把英文标签图片换成中文文字，并加一条浅色底轨（`estimated` 样式）；归一化、条宽高与 `RGB` 公式在 `data.rs::stat_normalised` / `stat_bar_rgb` 中按上述公式实现并被 `ui.rs::draw_battle_sidebar` 使用（分母常量为 `STAT_DENOM_*`，测试 `decompiled_defaults_and_stat_formulas_match`）。原版 `n` **不 clamp**：`Puppets.xml` 实有 HP 255（`255/250 = 1.02`）、FDef 255 与 SDef 255（`255/205 ≈ 1.2439`）的样式，条宽按 `0.5w * n` 可略超半栏；颜色按 .NET x64 unchecked `(byte)(double)` 计算（向零截断取低 8 位，`255/250 → RGB(251,4,65)`、`255/205 → RGB(194,61,79)`）。重制版 `data::csharp_unchecked_byte` / `stat_bar_rgb` 复刻此行为，不再 clamp。

来源：`PageBattleMain.SetPlayerBaseStats` / `SetEnemyBaseStats`（RVA `0x322C` / `0x397C`，`ev_15a8e0f3d555ec9c84ae150aa6480ca0cb8cb32a0523605da8552db9fcb9a5be`）；`PuppetStats`（`ev_191d7fea5b47c4105459d22aee4b577df7c5e6ea5227505cc62533b2687a1d1f`）。

---

## 7. 技能倍率面板（`PageBattleMove`，RVA `0x4F6C` / `0x51F8`）

- 显示条件：只在「技能」页且 `battle_context_menu == 2` 时显示；`PageBattleMove.Loop`（RVA `0x44EC`）读 `player_skills` 4 × u16（`AddrPlayerSkills + 0/2/4/6`，`ReadU16` RVA `0x47F8`）。原版只有当 **4 个 id 全非 0**（`flag3 = id1 != 0 && id2 != 0 && id3 != 0 && id4 != 0`）且敌方人形 `PuppetEntity.FindPuppet` 非空时，才调用 `SetPlayerSkills`（RVA `0x4F6C`）更新 4 个图标；否则该面板保持旧图（不会主动清空）。
- 图标位置（`SetPlayerSkills` RVA `0x4F6C` / VA `0x404F6C`）：
  - 左侧栏显示技能 1 和 3，右侧栏显示技能 2 和 4；
  - 图标宽度 `0.8 * sidebar_width`，高宽比 `32/64 = 0.5`（4 个图标都取 `main_left.Width * 0.8`）；
  - 上排（技能 1/2）bottom margin `0.23 * sidebar_height`；下排（技能 3/4）bottom margin `0.055 * sidebar_height`；
  - **横向贴游戏侧对齐（XAML 确认）**：`PageBattleMove.xaml` 中 `player_skills_left` 是 `HorizontalAlignment="Right"`、其中的图像也是 `HorizontalAlignment="Right"`；`player_skills_right` 是 `HorizontalAlignment="Left"`、其中图像也是 `HorizontalAlignment="Left"`。因此左栏图标左边缘 = `sidebar.x + sidebar.w - 0.8w`（即 `x + 0.2w`，右边缘贴游戏窗口可见边框），右栏图标左边缘 = `sidebar.x`（贴游戏窗口可见边框）。不是居中（旧重制版居中导致离游戏边框还有 16px 空隙）。`window_width_offset = 16`（左右各 8px）对应原版 WPF 非客户区边框，使 0.8w 图标恰好从侧栏外沿贴到游戏可见边缘；
  - 左侧用 `*_left.png` 图标，右侧用 `*_right.png` 图标（`Resources/Effectiveness/`，64×32）。
- 倍率计算（`SetPlayerSkills`）：仅当 `skill != null && enemyPuppet != null && skill.SkillCategory.Damaging` 为真时，`damageMultiplier = skill.SkillType.AttackMultiplierAgainst(enemy.Type1, enemy.Type2)`；否则 `damageMultiplier = null` → `blank_{left|right}.png`。
- 图标选择（`ReplaceEffectivenessImage` RVA `0x51F8` / VA `0x4051F8`）：

| 倍率 | null（空/非伤害/无敌人） | 0 | 0.25 | 0.5 | 1 | 2 | 4 |
|---|---|---|---|---|---|---|---|
| 图标 | `blank_{left\|right}` | `x0_{left\|right}` | `x0.25_{left\|right}` | `x0.5_{left\|right}` | `x1_{left\|right}` | `x2_{left\|right}` | `x4_{left\|right}` |

  ILSpy 确认它是对 `0.0 / 0.25 / 0.5 / 1.0 / 2.0 / 4.0` 的**精确相等** `if/else` 链，其余任何值都落到 `blank_{left|right}.png`（不是按四分之一取整）。重制版 `data::multiplier_icon_key` 现改为同样的精确匹配，`multiplier_label` 也经由同一映射生成。
- 技能类别（`SkillCategory`，`.cctor` RVA `0x6500`，`FindByName` RVA `0x64C8`，`Damage` 字段）：

| 名称 | Id | `Damaging` | 中文 |
|---|---|---|---|
| `Focus` | 0 | `true` | 集中攻击 |
| `Spread` | 1 | `true` | 扩散攻击 |
| `Status` | 2 | `false` | 变化 |

- 数据解析：`SkillDex.Init`（RVA `0x6574`）读取 `.\Config\Skills.xml`，按根节点的 `<skill id="0x....">`（十六进制）存入 `SkillList`；`SkillDexEntry` 构造器（RVA `0x6690`）解析 `internalId`（十六进制）、`name`、`description`、`type`（属性名）、`category`（Focus/Spread/Status）、`sp`、`accuracy`、`power`、`priority`。`SkillDex.FindSkill` RVA `0x6618`。重制版 `data.rs` 的解析与字段一致。
- 重制版在每个图标上方额外绘制中文说明，如「技能1 · ×2 克制」「技能2 · ×0.25 强抵抗」「技能3 · ×0.5 抵抗」「技能4 ×1 普通」（`estimated` 新增）；倍率图标选择用 `data::multiplier_icon_key` / `skill_multiplier`，测试覆盖。
- **倍率提示靠外边缘（重制版新增，`estimated`，来自 `attachments/picture-3.png` 反馈）**：提示文字不再水平居中于图标，也不贴游戏边框，而是靠近外边缘对齐——左侧栏左对齐到 `ix`（图标列外缘），右侧栏右对齐到 `ix + icon_w`（图标列外缘），提示底色在图标上方、远离游戏画面。图标列本身仍按 XAML 规则贴齐游戏侧（左栏 `x + 0.2w`、右栏 `x`），因此图标紧邻游戏边框、提示文字位于外侧。实现：`ui.rs::draw_battle_sidebar` 的 `Page::BattleMove` 分支。
- **全零门控与保留旧图已落实**：`PageBattleMove.Loop` 中 `flag3 = id1 != 0 && id2 != 0 && id3 != 0 && id4 != 0`，只有 `(num8 | flag5) & flag3 & flag2`（`skillsValid && enemyValid && (skillChanged || enemyChanged)`）成立时才调用 `SetPlayerSkills`；门控关闭时原版 WPF 控件保持上一次有效图像（XAML 初始为 `blank_left/right.png`）。重制版 `data::skill_multipliers_if_valid` 复刻计算门控，`App::skill_mults` 保留上一次有效倍率数组（绑定/解绑时重置为 `[None;4]`），`ui.rs` 停靠视图直接使用该缓存；初始状态显示空白，与原版一致。证据：`PageBattleMove.Loop` RVA `0x44EC` / VA `0x4044EC`、`SetPlayerSkills` RVA `0x4F6C` / VA `0x404F6C`（`ev_04cccdd56265f83e2f8091f34b3f2c35c16b40a8019d0d4e9cd3dfafbcb6ecb5`、`ev_1cacff6464bf4ad287576e19a0de998a16452e9973c3dc4602d66d14852b98a4`）。
- **技能图标不依赖我方人形是否有效（§0.4 本轮落实）**：`PageBattleMove.Loop` 的调用是 `SetPlayerSkills(puppetEntity2, ...)`，只传敌方人形；`flag2` 只检查敌方人形解析成功，`flag3` 只检查四个技能 id 非零。因此即使我方人形暂时无效（`flag == false`），原版仍会更新四个技能图标；只有属性/弱点面板各自按本侧有效人形更新。重制版 `ui.rs::draw_battle_sidebar` 已把技能图标列从「本侧 puppet 必须有效」的提前返回中拆出，独立按 `d.skill_mults`（`data::skill_multipliers_if_valid` 仅依赖技能全非零 + 敌方有效）绘制。证据：`ev_74ad3e6b4d45cf037bfac48da26aa3bd53c8d68a84053edd7a6fbc514f7bdcd6`（`PageBattleMove` 576 行 ILSpy，`Loop` 第 111–205 行）。

来源：`PageBattleMove.SetPlayerSkills` / `ReplaceEffectivenessImage`（RVA `0x4F6C` / `0x51F8`，`ev_365c73421f15078c2d08d86d29a7bbd039be86069e77dabd5c97b94858870f70`）；本轮逐类型 ILSpy 复核 `ev_04cccdd56265f83e2f8091f34b3f2c35c16b40a8019d0d4e9cd3dfafbcb6ecb5`（`PageBattleMove`）、`ev_b93ff376b201df4c4677f19dc06f6ed914de45db9a0f83244a169c27a8067623`（`PageBattleMain`）、`ev_c4e569735cbe6dd6ba71677e18bae245df6e4cdbb05ae1a730aa52838ba58f26`（`PageOverworld`）、`ev_5c1de8edc25f9bce99a2005f620183715facb90f3425036aae426edb707da2f2`（全量 2,562 行）；原版 `Views\PageBattleMove.xaml` 第 35–38、55–57 行（技能图标 `HorizontalAlignment`）；`SkillCategory`（`ev_fbd6ded9243fa3a8b60fa74af9034444256c09f774105a5abd6e16cee925e300`）；`SkillDex`（`ev_e08541d30e81156bb3fe105996a17c4428de817e748e7663f8799f89e9ad066c`）；`SkillDexEntry`（`ev_ff19a75d4ea747d033512acba69b675f5658736f46a37c5f6cd6efbb4d4acdc1`）；`ElementalType`（`ev_74fa53c2...`）。

---

## 8. 其他界面比例与规则

### 8.1 原版（反编译得到）

| 项 | 值 | 来源方法/地址 |
|---|---|---|
| 属性图标宽度 | `0.6 * sidebar_width`，横向靠游戏侧：左栏 `margin.Right = 0.1w`（左边缘 = `x + 0.3w`），右栏 `margin.Left = 0.1w`（左边缘 = `x + 0.1w`） | `PageBattleMain/PageBattleMove.SetPlayerTypes`（`0x2ADC` / `0x481C`）、`SetEnemyTypes`（`0x2C60` / `0x49A0`） |
| 属性图标 top margin | 类型 1：`0.02 * sidebar_height`；类型 2：`0.1 * sidebar_height` | 同上 |
| 属性图标宽高比 | `128 : 68`（`Resources/Types/type_*.png` 实测 128×68） | 资源文件 + 上述方法 |
| 弱点面板起始 | `margin.Top = 0.2 * sidebar_height` | `SetPlayerWeaknesses`（`0x2DE4` / `0x4B24`）、`SetEnemyWeaknesses`（`0x2F50` / `0x4C90`） |
| 弱点类别标签 | 横向 margin `0.04w`，纵向 `0.01h` | `PopulateResistanceImages`（`0x30BC` / `0x4DFC`） |
| 弱点属性小图标 | 宽 `0.25 * sidebar_width`，高按 128×68 比例；左 margin `0.05 * sidebar_width`，下 margin `0.01 * sidebar_height`；`WrapPanel` 左 margin `0.04 * sidebar_width` | 同上 |
| 弱点类别标签颜色 | 原图 `Resources/UI/full_resistance_label.png` 与各 `label_*.png`；重制版中文标签对应颜色见 `ui.rs::weakness_label_color`（`estimated` 取色） | 原版资源 |
| 技能图标横向位置 | 左栏 `player_skills_left` 右对齐（图像 `HorizontalAlignment=Right`，宽 `0.8w`）→ 左边缘 `x + 0.2w`，右边缘贴游戏侧；右栏 `player_skills_right` 左对齐（图像 `HorizontalAlignment=Left`，宽 `0.8w`）→ 左边缘 `x`，贴游戏侧 | `Views\PageBattleMove.xaml` 第 35–38、55–57 行；`PageBattleMove.SetPlayerSkills`（`0x4F6C`） |
| 侧栏网格宽度/对齐 | `main_left`、`main_right` 均 `Width=160`（随 `Reposition` 覆写宽度），左栏 `HorizontalAlignment=Left`、右栏 `HorizontalAlignment=Right`；类型图标左栏右对齐/右栏左对齐 | `Views\PageBattleMain.xaml` 第 20–79 行、`Views\PageBattleMove.xaml` 第 20–59 行 |
| 地图缩略图 | 宽 `0.85 * sidebar_width`，top margin `0.02 * sidebar_height`；图片 128×128（`Content/Map/Map*.png`，`map_unknown.png` 同尺寸） | `PageOverworld.SetMinimapImage`（`0x56E8` / `0x4056E8`） |
| 地图编号文本 | 十进制字符串，长度不足 3 时在前面补 `'0'`（如 `1` → `"001"`）；文件 `Content/Map/Map{text}.png`，不存在时用 `Resources/UI/map_unknown.png` | 同上；重制版 `data::map_id_text` 实现并有测试 |
| 页面背景 | `Resources/UI/background_blue.png` 平铺（64×64） | 原版资源 + 页面 XAML |
| 主窗口内容 | `MainWindow.xaml` 只有一个 `Frame`（`NavigationUIVisibility=Hidden`，禁用垂直滚动条），窗口标题 `TPDP Battle Helper`；三页 XAML 背景为 64×64 `VisualBrush` 平铺 | `MainWindow.xaml`；`Views\PageBattleMain.xaml` 第 10–16 行等 |
| 面板/条颜色标签 | 原版能力值标签图片 `resources/stats/stat_hp.png`、`stat_fatk.png`、`stat_fdef.png`、`stat_satk.png`、`stat_sdef.png`、`stat_speed.png` 与 `full_stats.png`（嵌入程序集清单资源）；标签 XAML 固定 `Height=20`，条 XAML 初始 `Height=12` 并被 C# 覆写为 `0.02h`，条有 `Stroke="White"` | `PageBattleMain` 资源清单；`Views\PageBattleMain.xaml` 第 35–78 行 |

### 8.2 重制版新增 / 估计（原版没有，标 `estimated`）

| 项 | 值 | 说明 |
|---|---|---|
| 选择窗口主界面尺寸 | `1280×760`（无边框，自绘标题栏，可拖动） | 与原版 16:9 画面相同的基准尺寸；`estimated` |
| 左侧操作卡宽度 | `548 px` | `estimated` |
| 右侧预览卡宽度 | `668 px` | `estimated` |
| 预览侧栏宽度 | `154 px`（预览画布高 `552 px`） | `estimated`；沿用原版比例但为缩小预览 |
| 停靠时顶部控制条区 | 高 `40 px`（原版 `titlebar_height`）；按钮「跟随:开/关」「换窗」「×」高 `24 px` | 控制条画法 `estimated`；高度/页面起始位置使用 `MainWindow.Reposition` 的 `TITLEBAR_HEIGHT` 与 `page.Height = max(game_h - 40, 0)` |
| 停靠页面内容高度 | `max(game_h - titlebar_height, 0)`（960×760 游戏 → `720 px`，侧栏高也是 `720 px`） | 原版 `MainWindow.Reposition` RVA `0x25F0`：`page.Height = num`、`main_left.Height = main_right.Height = num`；重制版 `game::compute_content_height` + `main.rs::draw_docked`（测试 `layout_uses_original_formula_and_compact_fallback`） |
| 手动模式页面标签栏 | 高 `22 px`；「野外」「战斗」「技能」 | `estimated`；仅自动跟随时关闭时显示；位于页面顶部 `y = 40 px` 起 |
| 停靠时非客户区偏移 | `window_width_offset = 16 px` 按窗口比例分配到左右各 `8 px`，使 `page.w = overlay_w - 16`、中央画布宽 `page.w - 2*side`（960×760 游戏下为 `1264` / `944`）；每侧 8 px 对应原版 WPF 窗口的非客户区，使侧栏宽度 `side=160` 时贴游戏侧内容正好对齐游戏可见边缘 | 用原版 `MainWindow.Reposition` 的 `page.Width` 公式与 WPF 默认边框；无边框窗口的 8 px 视觉留边为 `estimated` 呈现方式 |
| 窗口列表行高 | `40 px`，一屏 4 行，可滚轮滚动 | `estimated`（为新增的「从工具启动游戏」区腾出空间） |
| 演示模式自动轮播 | 每 `6` 秒切换 野外→战斗→技能 | `estimated`（仅内置演示，真实游戏由内存驱动） |
| 中文字体 | Windows 自带 `C:\Windows\Fonts\simhei.ttf`（黑体），找不到时依次尝试 simfang/simkai/msyh/simsun | `estimated`；未复制系统字体 |
| 演示人形 | 我方 Reimu（id `0x0001`，style 0，通常，无/幻）；敌方 Marisa（id `0x0002`，style 0，通常，光/雷）；地图 id 1 | `estimated`（真实数据来自 `Config/Puppets.xml`） |
| 演示技能 | 依次取第一个伤害类且威力 > 0 的技能：EARTH、ELECTRIC、SOUND、FIRE 各一个 | `estimated`；对 Marisa（光/雷）得到 `×2、×0.25、×0.5、×1`（测试 `skill_multiplier_uses_decompiled_gates` 验证） |
| 游戏最小化跟随 | 游戏窗口最小化时助手最小化，恢复时恢复显示 | `estimated` 新增 |
| 游戏关闭处理 | 绑定进程/窗口消失后自动解除绑定并回到选择界面（不退出程序） | `estimated`；原版是 3 秒内 `Shutdown()` 退出 |
| 原版「自动匹配进程」 | 重制版取消自动扫描，改为列出可见顶层窗口让用户手动选择并点击绑定 | 按用户要求 2；游戏标题/进程名命中的窗口仍标记「推荐游戏」（标题使用原版前缀匹配） |
| 自动跟随开关默认 | 开（`true`） | 按用户要求 3；`estimated`。关闭开关时仍会在绑定时完成一次初始贴靠，之后不再跟随移动 |
| 面板刷新与贴靠节流 | `refresh_interval_secs(rate) = (1000 / rate) ms`（30 → `0.033 s`） | 用原版整数除法公式（见 §1） |
| 角色/技能名 | 保留 `Puppets.xml` / `Skills.xml` 中的原文（英文/日文） | 界面其余文字为中文 |
| 助手主窗口识别 | 仅可见、同进程、标题非空，优先类 `MINIQUADAPP`；排除隐藏 OpenGL/IME 窗口 | 修复隐藏 `NVOpenGLPbuffer` 被误当作主窗口（§4.1）；`estimated` |
| 宽屏/全屏紧凑侧栏 | `side_margin < 40 px` 时使用双栏面板（见 §4.1） | `estimated`，重制版新增 |
| 目标窗口/内存轮询 | 独立工作线程，33 ms 一次；绘制线程只读通道快照 | 修复进入战斗卡死路径（§9）；`estimated` |
| 技能倍率提示对齐 | 靠外边缘对齐：左栏左对齐 `ix`（图标列外缘），右栏右对齐 `ix + icon_w`（图标列外缘），远离游戏画面；图标列本身仍按 XAML 规则贴游戏侧（左栏 `ix = x + w - 0.8w`，右栏 `ix = x`） | `ui.rs::draw_battle_sidebar`；用户反馈 `attachments/picture-3.png`（sha256 `56f1d139a9e8c4db8f3d220997e2525c9ed0652a57a05ce28fa4a092a1d34c2f`）；倍率门控/精确匹配见 §7；`estimated`（提示样式部分） |
| 普通贴靠时助手窗口层级 | 直接位于绑定游戏窗口的下一层（`SetWindowPos` insert-after 游戏 HWND）；每次 33 ms 更新节拍（与自动跟随开关无关）检查并在被其它窗口插入后自动贴回；稳态只查询、不写入；不再用 `HWND_BOTTOM` 沉到所有窗口最底 | `main.rs::update` → `enforce_zorder`、`win.rs::place_after` / `is_directly_below` / `visible_window_above`；用户反馈；`estimated` |
| z-order 判定忽略隐藏窗口 | 沿 `GetWindow(GW_HWNDPREV)` 向上跳过 `IsWindowVisible == 0` 的窗口（本机实测有隐藏的 `IME` / `Default IME` 窗口位于原始 z-order 链上），只比较可见顶层窗口 | `win.rs::visible_window_above`；`--self-test` 实测；`estimated` |
| 紧凑侧栏窗口层级 | 宽屏/全屏紧凑侧栏使用 `HWND_TOPMOST` + `SWP_NOACTIVATE`（不要求位于游戏下一层） | `main.rs::apply_overlay_now`；原逻辑保留；`estimated` |

### 8.3 位置与缩进设置（重制版新增，`estimated`，用户反馈：「又有点过头了，加个设置选项让用户自己调位置缩进就好了」）

原版把贴合几何写死在 `MainWindow.Reposition`（§4）里，用户无法调整。重制版保留原公式为默认值，并新增设置页（顶部「设置」按钮，选择界面与停靠界面都可用）让用户自己微调。所有设置保存在原版配置目录下的 `Config/UserSettings.toml`（独立文件，不修改原版 `AppSettings.toml`；每次调整立即写入，重启读取；删除该文件即恢复默认）。

| 设置项 | 键 | 默认 | 范围 | 步进 | 作用 |
|---|---|---|---|---|---|
| 水平偏移 X | `offset_x` | `0 px` | `-400 .. 400 px` | `5 px` | 在贴合/紧凑公式算出的助手窗口 X 上直接相加（负数向左、正数向右） |
| 垂直偏移 Y | `offset_y` | `0 px` | `-400 .. 400 px` | `5 px` | 在助手窗口 Y 上直接相加（负数向上、正数向下） |
| 左侧缩进 | `gap_left` | `0 px` | `0 .. 120 px` | `2 px` | 左栏内容从「贴游戏侧（右边缘）」向左侧缩进的额外间距；侧栏蓝色背景仍铺满原区域 |
| 右侧缩进 | `gap_right` | `0 px` | `0 .. 120 px` | `2 px` | 右栏内容从「贴游戏侧（左边缘）」向右侧缩进的额外间距 |
| 顶部缩进 | `indent_top` | `0 px` | `0 .. 200 px` | `5 px` | 左右侧栏内容整体从页面顶部（40 px 标题栏/控制条区之下）再向下缩进 |
| 宽屏自动紧凑侧栏 | `compact_auto` | `true`（开启） | 开 / 关 | 开关 | 开：沿用 §4.1 的紧凑侧栏回退（`side_margin < 40 px` 时）；关：始终使用原版贴合公式（`side = max((overlay_w - game_w)/2, 0)`），配合偏移设置由用户自己摆放 |

- 偏移在 `game::compute_layout` 中对贴合与紧凑两种布局都生效（`compute_overlay_rect` 同步）：
  `helper.x = 公式 x + offset_x`，`helper.y = 公式 y + offset_y`。
- 缩进通过 `game::sidebar_inset_pixels` / `sidebar_rects` 实现：`left_content = (x, y + indent_top, w - gap_left, h - indent_top)`，`right_content = (x + gap_right, y + indent_top, w - gap_right, h - indent_top)`；`ui::draw_battle_sidebar` / `ui::draw_minimap` 接收 `(full_rect, content_rect)`，背景与边框仍按整栏绘制，内容按缩进后的矩形排布（默认值下两者完全相同，即原版布局）。所有间距随窗口缩放比例 `scale = screen_w / overlay_w` 同比缩放。
- 设置页（`Mode::Settings`，1280×760 设计坐标）：左侧卡片 5 个步进调节行 + 紧凑侧栏开关 + 「恢复默认」「保存并返回」；右侧卡片为 1920×1080 虚拟桌面上 960×760 游戏窗口的实时示意图（蓝框助手窗口、浅蓝块左右侧栏内容、绿框游戏窗口），随设置即时变化；窗口可拖动顶部区域移动，与选择界面同一套样式（`estimated` 样式）。
- 进入设置页时临时把助手窗口居中到 1280×760 并置前（暂停跟随/层级纠偏），「保存并返回」后若此前处于停靠状态则恢复跟随并立即按新设置重新贴靠。「恢复默认」只重置位置/缩进/紧凑开关，保留已记住的游戏目录。
- 原版没有对应代码：原版固定几何仍在 §4；设置项全部为 `estimated` 新增，默认值不会改变原版公式的结果。

### 8.4 从工具启动游戏并自动绑定（重制版新增，`estimated`，用户反馈：「加一个直接从工具启动游戏的功能，选择游戏目录，直接用工具启动并自动绑定」）

| 项 | 值 | 说明 |
|---|---|---|
| 游戏主程序候选（优先级顺序） | `SoD-Extended-CN-Final.exe`、`sod_extended.exe`、`幻想人形演舞-ユメノカケラ-.exe`、`TPDP Shard of Dreams.exe`、`Shard of Dreams.exe`、`幻想人形演舞-梦之碎片-.exe` | 前两项对应原版 CN-Fixed README 声明支持的两个汉化构建；大小写不敏感；`game::GAME_EXE_CANDIDATES` |
| 目录识别规则 | 所选目录内先精确匹配候选名；否则取名称含 `sod` / `tpdp` / `shard` / `幻想人形演舞` / `ユメノカケラ` / `梦之碎片` 的 `.exe`，排除 `helper` / `updater` / `アップデーター` / `unins` / `arcpatch` / `setup` / `install` / `crash` / `dxgi`；仍找不到则向下扫描最多 2 层子目录（跳过 `helper`/`save`/`dat`/`content`/`resources`/`config` 与隐藏目录） | `game::resolve_game_exe`。实测本地原版目录的 `4.0` 子目录下同时存在 `SoD-Extended-CN-Final.exe` 与 `幻想人形演舞-ユメノカケラ-.exe`，优先选中前者 |
| 目录选择 | Windows 原生文件夹选择对话框 `SHBrowseForFolderW`（`BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE | BIF_EDITBOX`，标题「请选择游戏所在目录（包含游戏主程序的文件夹）」） | `win::select_folder_dialog`；选择结果与主程序路径保存到 `Config/UserSettings.toml`（`game_dir` / `game_exe`） |
| 启动方式 | `Command::new(game_exe).current_dir(game_dir).spawn()`（不附加游戏参数；`--self-test` 会用本程序 `--mock-game` 进程代替真实游戏） | `win::spawn_process`；不等待、不注入、不修改游戏 |
| 等待窗口轮询 | 每 `0.25 s` 枚举一次可见顶层窗口（不含自身 PID）；超时 `45 s`；启动进程若在 `1.5 s` 后已退出，则优先绑定新出现的疑似游戏窗口，`2.5 s` 后也接受已在运行的疑似游戏窗口，`8 s` 仍无任何新窗口且无游戏窗口则报失败 | `main.rs::poll_pending_launch`；状态栏/启动区提示实时显示 PID 与已等待秒数 |
| 自动绑定优先级 | 新窗口（不在启动前窗口集合中）按分数取最小：① PID == 启动的子进程 `0`；② 进程完整路径 == 启动的主程序 `1`；③ 进程路径位于所选游戏目录内 `2`；④ 命中原版标题前缀/进程名规则（`likely_game`）`3` | 绑定复用与手动选择完全相同的 `Binding::real` + `TargetWorker` 路径；绑定后状态显示「已启动游戏并自动绑定：窗口标题（PID …）」 |
| 取消/失败 | 等待中可点击「取消等待」（游戏继续运行）；超时或进程退出给出中文原因，不影响之后在窗口中手动选择绑定 | `UiAction::CancelLaunch`；状态色 `Warn/Bad` |
| 界面 | 选择界面左卡片顶部新增「① 从工具启动游戏」：游戏目录显示、`选择游戏目录`、`启动游戏并自动绑定`（未选目录时点击会先弹目录选择，选完立即启动）、已识别主程序行、启动提示行；窗口列表下移为「② 手动匹配游戏窗口」，自动跟随为「③ 自动跟随游戏开关」 | `main.rs::draw_picker`；`estimated` 布局 |

默认设置下偏移/缩进全为 0、`compact_auto = true`，窗口几何与 §4 原版公式一致；启动/自动绑定流程为原版没有的新功能（原版要求先手动启动游戏，再运行工具，人工等 3 秒定时器扫描进程）。

---

## 9. 未确认 / 已知差异

> **2026-12-20 实机更新**：在 `SoD-Extended-CN-Final.exe` ver1.103（汉化补丁，窗口模式）上实测，6 个内存地址读取、战斗面板与技能页数据、窗口贴靠跟随与技能倍率提示显示正常（见 README 截图）。下面各条里的「未实机验证 / 未在真实游戏窗口上复测」描述的是当时模拟窗口自检的验证边界；全屏、DPI 缩放、设置页与启动流程仍未在真实游戏上验证。

1. **原版 XAML 像素排版**：`MainWindow.xaml` 等被编译为 BAML（嵌入 `TPDP Battle Helper.g.resources`，资源大小 12,794 B），BAML 本身仍未解码；C# 逻辑与页面代码比例来自 ILSpy 反编译（含 `InitializeComponent` 的 `Application.LoadComponent` 调用，RVA `0x2814` / VA `0x402814` 等）。本轮已直接只读原版源码树里的同名 XAML 文件（`TPDP_SoD_CN_Final\...\MainWindow.xaml`、`Views\PageBattleMain.xaml`、`Views\PageBattleMove.xaml`、`Views\PageOverworld.xaml`），确认了侧栏 160 宽、控件 Alignment、标签/条默认尺寸与技能图标贴边等布局事实；其余中文重制版样式仍为 `estimated`。原版运行时窗口在这台电脑上未能成功截图（capture 报告「The program didn't show a window to picture」），所以没有原版对比图，精确像素位置以代码/XAML 为准（`unk_c6b1157fa6d572f6`）。
2. **原版窗口是否透明/置顶**：未能从反编译确认；重制版采用「保持自己在游戏窗口下方 + 左右侧栏可点击」的方案，不遮挡游戏中央画面（`estimated`）。
3. **内存地址未实机复测**：6 个地址来自原版 `AppSettings.toml` 与 `GameHook` 默认值（`.cctor` RVA `0x2530`），并在原版 README 中声称对 `sod_extended.exe` 与 `SoD-Extended-CN-Final.exe` 有效；本次没有启动游戏验证。重制版已在 `--self-test` 中用 Win32 `OpenProcess`/`ReadProcessMemory` 对自身进程哨兵成功读取（见 `app/src/game.rs`）。
4. **原版 `ReadAddress` 的 32 位地址截断**：`GameHook.ReadAddress` 的 IL 在 `startAdress + address` 后 `conv.i4` 再 `conv.i`（`ev_dc804525806e6293bb1c82d47f12d98d096ee0c70571ab889bf01672220bed88`）；对 32 位游戏进程是正确的，对 64 位进程会截断。重制版使用完整 64 位地址，不使用截断（行为对目标游戏等价，且更稳）。
5. **「自动跟随游戏开关」语义**：按用户三条要求实现为「绑定后自动跟随开关（默认开）」，覆盖窗口位置/尺寸、最小化/恢复、野外/战斗/技能页自动切换、游戏关闭自动解绑。如果用户还想要别的含义（例如只跟随窗口激活/置前），需要再确认（`unk_0ef402dae2477783`）。
6. **原生 Deep 反编译边界**：主程序 exe 是 .NET apphost，Ghidra 的 native 伪 C 只能确认 hostfxr/DLL 绑定与启动链：`0x14000f350`（绑定 `TPDP Battle Helper.dll`）、`0x140001140`（解析 `hostfxr.dll`）、`0x14000f6b0`（apphost 主加载）、`0x14000ec60`（查找 hostfxr）；托管逻辑位于 DLL 的 IL 体中，Ghidra 无法反汇编（如 `0x4020B4` / `0x40232C` 均失败），故函数地址以托管元数据 RVA/VA 为准，源码级结果来自 ILSpy（`managed_ilspy_decompile`）。`native_strings_find` 对 DLL 只命中 `.rsrc`（数据段限制；托管字符串在 `.text` 的 `#US/#Strings` 堆），`native_bytes_find` 已在 `.text` 定位到 `battle_flag`（VA `0x40B164`）和 `AppSettings.toml`（VA `0x40B014`），`native_xrefs_list` 对两者为 0（IL 通过元数据 token 引用字符串）。
7. **原版每 3 秒自动扫描进程** 被手动匹配取代；原版 `MoveWindow` 移动游戏窗口被移除（避免干扰游戏窗口）。
8. **人形/技能名**保留 `Puppets.xml` / `Skills.xml` 原文；其余界面文字全部中文。
9. **问题 1 修复的验证边界**：已在本机用真实 Win32 模拟目标窗口（960×760 → 移动 → 1100×820 改尺寸 → 关闭/重开自动跟随 → 1600×900 紧凑侧栏）实测助手可见 HWND 的位置、尺寸、渲染尺寸与不抢焦点；**未在真实游戏 `SoD-Extended-CN-Final.exe` / `sod_extended.exe` 上复测**（真实窗口标题、DPI 缩放、全屏行为仍未知）。
10. **问题 2（进入战斗后卡死）**：旧构建在绘制线程每 33 ms 同步调用 6 次 `ReadProcessMemory`，并在 `draw_docked` 里调用 `GetWindowRect(game_hwnd)`、`update()` 里每帧 `SetWindowPos(own_hwnd, game_hwnd, ...)` 引用游戏窗口调整 z-order（且 `own_hwnd` 还错误地指向隐藏的 NVOpenGLPbuffer 窗口）。本次改为：目标窗口几何、进程存活与内存读取全部在独立 `TargetWorker` 线程中按 33 ms 轮询，绘制线程只读通道快照；z-order 改用 `App::enforce_zorder` 在每次 33 ms 更新节拍检查可见窗口层级，只有被其它可见窗口插入中间时才把助手直接插回游戏窗口正下方（稳态只做 `GetWindow`/`IsWindowVisible` 查询，绘制线程不做每帧跨进程写入；紧凑模式仍由自身 HWND 置顶 `SWP_NOACTIVATE`）；恢复最小化用 `SW_SHOWNOACTIVATE`；战斗页不再按 `map_id` 加载地图纹理。`--self-test` 实测真实 HWND 跟随/缩放与渲染尺寸更新、连续 90 次战斗状态切换耗时 0.0 ms、界面未阻塞；但**未能在真实游戏中复现原卡死并确认已完全消除**（真实游戏内战斗切换等待实测）。
11. **倍率提示靠外边缘 + 助手固定在游戏窗口下一层（含最新反馈）**：根据 `attachments/picture-3.png` 的最新反馈，技能倍率提示改到图标列外缘（左栏左对齐 `ix`、右栏右对齐 `ix + icon_w`），远离游戏画面；技能图标列本身仍按 XAML 贴游戏侧（左栏 `x + 0.2w` 右对齐、右栏 `x` 左对齐）。同时能力值中文标签按最新要求改为「生命 / 集弹 / 集防 / 散弹 / 散防 / 速度」（原为 物攻/物防/魔攻/魔防）。普通贴靠仍由每次 33 ms 更新节拍（`App::enforce_zorder`）检查可见窗口层级，若被其它可见窗口插入中间就调用 `SetWindowPos(own, game_hwnd, SWP_NOMOVE|SWP_NOSIZE|SWP_NOACTIVATE)` 把助手直接插回游戏窗口正下方；稳态下只做查询、不做跨进程写入；紧凑侧栏仍置顶 `SWP_NOACTIVATE`。`--self-test` 用两个本进程真实可见 Win32 窗口验证层级。**未在真实游戏窗口上复测**（真实游戏 z-order、全屏/DWM 与 DPI 行为仍待确认，见 `unk_e4dac87ae7551849`）。
12. **本次 Deep 复核落实的规则差异**：`PageBattleMove.Loop` 的四个技能 id 全非零门控与「门控关闭时保留上一次有效图标」已落实（`data::skill_multipliers_if_valid` + `App::skill_mults` 缓存，初始为空白，与 XAML 默认一致）；`PageBattleMain` / `PageBattleMove` 跳过瞬态无效人形 id 并保留上一帧已显示人形已落实（`App::shown_player` / `shown_enemy`）；`ReplaceEffectivenessImage` 的精确相等匹配已落实（`data::multiplier_icon_key` + `multiplier_label`）；技能图标左右贴游戏侧对齐已落实（`ui.rs::draw_battle_sidebar`）；能力值条按原版不 clamp 的 `n` 与 .NET unchecked `(byte)` 颜色公式计算（`data::stat_normalised` / `stat_bar_rgb`）。其余 `estimated` 项不变。`unk_2862a4055f3d5350`（真实游戏跟随/DPI/全屏）、`unk_3050e5f641b0e4f8`（真实战斗切换）、`unk_e4dac87ae7551849`（真实游戏下提示贴边/层级）仍开放。
13. **位置/缩进设置与从工具启动游戏（本轮新增，`estimated`）**：设置页的 5 个偏移/缩进项、紧凑侧栏开关、`Config/UserSettings.toml` 持久化与实时预览为本轮新增；默认值不改变原版贴合公式。`--self-test` 验证了设置页打开/调整/自动保存/读取/恢复默认/返回，以及真实 Win32 模拟目标窗口下 `offset_x=+20, offset_y=-10` 使助手同步偏移、恢复默认后回到原位；缩进像素由 `sidebar_inset_pixels` 单测与界面绘制路径覆盖（`cargo test` 的 `user_settings_shift_layout_and_disable_compact`、`sidebar_inset_pixels_follow_user_settings`、`user_settings_roundtrip_and_clamp`、`resolve_game_exe_prefers_supported_builds_and_searches_subfolders`），未在真实游戏窗口上目视缩进效果。启动游戏流程用 `--mock-game` 子进程实测了目录识别（优先 `SoD-Extended-CN-Final.exe`、支持 2 层子目录）、`选择目录→启动→等待窗口→自动绑定→跟随→进程关闭后解绑`；**目录选择对话框（`SHBrowseForFolderW`）与真实 `SoD-Extended-CN-Final.exe`/`sod_extended.exe` 的启动未自动测试**（需要人工点击系统对话框，且未在测试中真正启动游戏），如果真实游戏由启动器二次拉起或需要管理员权限，以实际运行为准（见 `unk_05f5efab3fed5acc`）。
14. **技能页左右栏独立更新（§0.4 本轮落实）**：原版 `PageBattleMove.Loop` 调用 `SetPlayerSkills(puppetEntity2, ...)` 只要求敌方人形有效与四个技能 id 非零，不要求我方人形有效；左右属性/弱点面板各自按本侧有效人形更新。重制版 `ui.rs::draw_battle_sidebar` 已把 `BattleMove` 技能图标列与「本侧 puppet 是否有效」解耦，避免我方瞬态无效时左栏技能 1/3 被一并隐藏；未在真实游戏瞬态切换中实机验证（仍属 `unk_e4dac87ae7551849` 的一部分）。

---

## 10. 证据索引

本次由工具记录的字节/反编译证据（`ev_...` 是 Craft Anything 证据 id）：

- `ev_0a81df03f9bec924de904d28c7fc6b6e2a62406238b367fec35694b683307f7a` — `TPDP Battle Helper.dll` 初始 ILSpy 全量反编译（2000 行已检查/共 2562 行；含 App、GameHook、MainWindow、Page*、ElementalType、SkillCategory、PuppetStats 等）
- `ev_991117626996a1fe7ad1f6d5c88b324f83885d2e04f166b782d45db3f5afe6a6` — `TPDP Battle Helper.dll` 程序集元数据：20 类型 / 122 方法 / 11 程序集引用 / 2 模块引用 / .NETCoreApp v8.0
- `ev_08fd555815cd098a3f95fdb68e80aed68df7dd43e78d2480c864eb16f478d0ab` — `managed_members_list` 全部 20 类型、方法与 RVA 地址
- `ev_3033a02104a02dfc9df3e9c0f5d73e7fc1c5412fcf7c001afa1d36c2a8fd5981` — `GameHook` 方法 RVA（`0x231F`/`0x232C`/`0x2470`/`0x24DC`/`0x2527`/`0x2530`）
- `ev_dc804525806e6293bb1c82d47f12d98d096ee0c70571ab889bf01672220bed88` — `GameHook` IL：前缀匹配、`OpenProcess(1040,true,pid)`、`MoveWindow`、`ReadAddress` 32 位截断、`FindGameBounds`
- `ev_d0691395b834546bc393984bda8011765ca38cc95ab38f4d744b32f491296377` — `MainWindow` 方法 RVA（`0x2594`/`0x25F0`/`0x2704`）
- `ev_8ac789b4a1af80627866dc9cd009cdcce8c260bfafcb126ff3cbdf2465255f32` — `MainWindow` IL：`Reposition` 整数除法节流与几何公式、`ScreenTransition`
- `ev_ffe01dc945e88efdbcf25554030e22c121073e2c5791cfc6cd2554327b8255dc` — `App` ILSpy 源码（`LoadSettings` RVA `0x20B4`，`OnStartup` 3 秒定时器 RVA `0x2050`，`<OnStartup>b__7_0` `0x22E4`）
- `ev_7a928d8211b1c5f356261b5c2a9b906018da8683d08b979f1dd433e754b00f56` — `GameHook` ILSpy 源码（默认地址与 `ReadAddress`/`FindGameBounds`/`Init`）
- `ev_2cd5364631ba16ff5f781e4cdb559fde214a0d3c714cf7ca6624ce822df85296` — `MainWindow` ILSpy 源码（`Reposition` / `ScreenTransition`）
- `ev_822571feda6b1a9e6ea973790f682bff1b8b6a18480ef1473543745c3961b4ea` — `PageBattleMain` 方法 RVA（`0x2898`/`0x2ADC`/`0x2C60`/`0x2DE4`/`0x2F50`/`0x30BC`/`0x322C`/`0x397C`）
- `ev_15a8e0f3d555ec9c84ae150aa6480ca0cb8cb32a0523605da8552db9fcb9a5be` — `PageBattleMain` ILSpy 源码（能力值 denominators、条宽稿底边距、颜色公式、弱点图标比例）
- `ev_ea1804ccdaf6454bdde44664925385ee0a41560281a3452e5deb65e188d89592` — `PageBattleMove` 方法 RVA（`0x44EC`/`0x47F8`/`0x481C`/`0x49A0`/`0x4B24`/`0x4C90`/`0x4DFC`/`0x4F6C`/`0x51F8`）
- `ev_365c73421f15078c2d08d86d29a7bbd039be86069e77dabd5c97b94858870f70` — `PageBattleMove` ILSpy 源码（技能门槛、4 个技能读两字节小端、图标底部 0.23h/0.055h、0.8w、倍率图标映射）
- `ev_c249e888c3c661819196d3d6187d45314ca011873e49c4c39fc3205b1a054d63` — `PageOverworld` 方法 RVA（`0x5628`/`0x56E8`）
- `ev_f784fd4ba0dd245c258f1ef4388c4cd1932fa8eca52ef6028b297ce9894818e6` — `PageOverworld` ILSpy 源码（地图 0.85w、0.02h、补零到 3 位、fallback）
- `ev_74fa53c2caa6482d1958362c1f84bb0ba483e6c8c90181d127b538a657fd527f` — `ElementalType` ILSpy 源码（17 属性、`Init` 相克表、`AttackMultiplierAgainst`）
- `ev_32b766e160b5ee45b50dd7a0143279a95779004174c19916e7d05da04d915336` — `StyleDexEntry` ILSpy 源码（五类分类算法与排序）
- `ev_191d7fea5b47c4105459d22aee4b577df7c5e6ea5227505cc62533b2687a1d1f` — `PuppetStats` ILSpy 源码（XML 六项能力值）
- `ev_fbd6ded9243fa3a8b60fa74af9034444256c09f774105a5abd6e16cee925e300` — `SkillCategory` ILSpy 源码（FOCUS/SPREAD/STATUS 及 `Damaging`）
- `ev_e08541d30e81156bb3fe105996a17c4428de817e748e7663f8799f89e9ad066c` — `SkillDex` ILSpy 源码（`Config/Skills.xml` 十六进制 id）
- `ev_ff19a75d4ea747d033512acba69b675f5658736f46a37c5f6cd6efbb4d4acdc1` — `SkillDexEntry` ILSpy 源码（internalId/name/type/category/sp/accuracy/power/priority）
- `ev_efed04b7a08073928ad8f1ee49701bdc5b9c77cbe9a2223e91653e8b04b6caee` — `PuppetDex` ILSpy 源码
- `ev_ea2b9211df39942bc1a5c6088199ef3171c71a6be07a90c7949aecd1b6167a54` — `PuppetDexEntry` ILSpy 源码
- `ev_e9da7c49d014cf54b89b9321069fbf11caaadac22ce14138204817c2d2043332` — `PuppetEntity` ILSpy 源码（`FindPuppet`）
- `ev_021820f76989771e964dc4f6beaa516888cb803ba2a93571640803f3984c35a7` — `Kernel32` ILSpy 源码（`OpenProcess` / `ReadProcessMemory` 签名）
- `ev_9417f349bd3989788056f882277969d4a9d18a2d74333f740846905de95881c2` — `TPDP Battle Helper.exe` triage（x64 PE、入口 `0x140011ad0`、MSVC、无符号）
- `ev_3a3a797c1bd3e5c4678f8ec514b38cfdd18c350284f65df9d62fd8db7e8bebdc` — exe 概览（521 函数 / 565 字符串 / 120 导入 / 12 库）
- `ev_0ea595341a9b27fb3b98cde492206309dd9533d419c5ff3e385e33b2857cf29c` — exe `native_strings_find` 141 条（`hostfxr.dll` `0x14001d0d0`、`TPDP Battle Helper.dll` `0x140024180`）
- `ev_e5d5058232396bd7cc7356821e99cf6bd172e92e8898172e8c0090d0b5c87d9a` — exe `sub_14000f350` Deep 伪 C（加载并校验绑定 DLL 名）
- `ev_cb21bdecbe5d7175c1ba67fb9c7cafa840d3a641f21b04db04ec2e72d59040bb` — exe `sub_140001140` Deep 伪 C（解析 `hostfxr.dll`）
- `ev_ab02534e87e9153238b2a32b44ae308a830a5863cbb93c38f46075824193cefc` — DLL 入口 `0x410A82` Deep 伪 C（`_CorExeMain()`）
- `ev_ed0ac6a27c6101fc53abb0c82112870e56833d05f2d01d9c4314a42a4b601fe9` — DLL `native_strings_find` 0 条（数据段限制）
- `ev_49cfadac0fb3642d34077863113187240a19ace4e0f0888f44b4690591998511` — DLL `native_bytes_find` UTF-16 `battle_flag` → VA `0x40B164` / 文件偏移 `0x9364`（`.text`）
- `ev_3cfea4c2f7590da0217dafd681f2442a984d791e54d130d998b18a9cde15efe2` — 本次重读 `MainWindow` ILSpy 源码（`Reposition` / `ScreenTransition` 复核）
- `ev_aa1876a8a2127e6a595cd387241937fdec99873c4999ec6ef83086db6bb2a9b4` — 本次重读 `GameHook` ILSpy 源码（前缀匹配、`OpenProcess(1040)`、`ReadProcessMemory` 复核）
- `ev_d036752d8da468f6ee0e98b7950ca865cf3b5a0b8ed0fbe64003ea39a0cdc3b3` — 本次重读 `App` ILSpy 源码（`LoadSettings` / 3 秒定时器复核）
- `ev_e11bd12a5f31c75251475db430dea66f0d8f83f667a4f7310e3dd52caa28c1e9` — 本次重读 `PageBattleMain` ILSpy 源码前 140 行（字段与循环声明）
- `ev_90d83dc0c9c54554b2c21e7163f1c16ffff24558c66bc1f0408f58195a723d2d` — 本轮对 `TPDP Battle Helper.exe` 的 `native_strings_find`（13 条：`hostfxr.dll` `0x14001d0d0`、`TPDP Battle Helper.dll` `0x140024180` 及 host 诊断/rsrc）
- `ev_c3ade98785076edb8e3de9186f507b4f0792fb8111e58949d8a28796debd20e8` — 本轮 Deep `native_function_pseudocode` `FUN_14000f350`（135 行，绑定 `TPDP Battle Helper.dll` 名称并校验）
- `ev_f1223e7a10666c8b5536481bd06c56c169d3a2bae7ca1c58d5908cf74e1d7529` — 本轮 Deep `native_function_pseudocode` `FUN_140001140`（85 行，解析/加载 `hostfxr.dll`）
- `ev_4d1a0a38533ac390abfc0274548699ca6df6979fe89a3ca2ebd5ab5042f65583` — 本轮 Deep `native_function_pseudocode` `FUN_14000f6b0`（432 行，apphost 主加载，转发 hostfxr_main*）
- `ev_5395e0022f4085f625eb1703f4f2742599f28e02c676f0975d370880ad65a065` — 本轮 Deep `native_function_pseudocode` `FUN_14000ec60`（283 行，查找 `hostfxr.dll`）
- `ev_472372bcb00ec72204ea6106a10cdc31021207d89866a811717c0fc83b6b9169` — 本轮 Deep `native_function_pseudocode` DLL 入口 `0x410A82`（`_CorExeMain()`）
- `ev_6855f8f2687d9f245b5b4eb9e07b737f72860a6f713ec6e339442c123cc1057d` — 本轮 `native_bytes_find` UTF-16 `AppSettings.toml` → VA `0x40B014` / 文件偏移 `0x9214`（`.text`）
- `ev_870b909e3019c68dfe64c74b6f5e7a384aa559900e1f3d4d7516c4421e7c1590` — `native_xrefs_list` `0x40B164`（`battle_flag`）0 条 native 引用（IL 元数据 token）
- `ev_7c2ac8f91b286f0f6b01565cb9a0e8f026d5cbe1ae2e8da7def7f530bf8f1835` — `native_xrefs_list` `0x40B014`（`AppSettings.toml`）0 条 native 引用
- `ev_cef9ba89600d9e5637b35cbde84cbddd5fb9a7d4f430ab756ce68020d21f38e7` — 本轮 DLL `native_strings_find` 仅 5 条 `.rsrc` 资源字符串（数据段限制）
- `ev_35f8b109ce3e078204f72caab06c4cb85c4edefa3a996abc27697bcf2be48737` / `ev_385114afd454b95d6230cc543181ced8dbca75920812ec5e089d9f915f350357` / `ev_9b0a48cd0c9fb806714d000133cbdf5563fd522a542eeced1156c96ec061e671` — 本轮通过 `core_evidence_browse` 重读 `GameHook` / `MainWindow` / `App` ILSpy 全文（核对 `main_left.Height = num`、`page.Height = num` 等）
- 本次（Deep 复核轮）`TPDP Battle Helper.exe`：
  - `ev_206ccb142b567c55f0d3365b5b12fb3de9412e7a6f140193f7ea224460da4fb4` — `native_strings_find` 名称/设置/消息正则 50 条命中（全部为 apphost/hostfxr、PE 导入与版本资源，无业务字符串）
  - `ev_bdfe9aad17ce2a2c40bebb678eeb79f2e146236583dd75fa997c7652e07f4499` — `native_strings_find` 宽正则 144 条命中（apphost 诊断/环境变量/注册表/DLL 绑定名）
  - `ev_707ef405c763e6ce8fb3add5558cab3f99df82f92caaee145700fad5465df027` — `native_functions_search` 14 个引用函数地址（`0x140001140`、`0x140002e30`、`0x140003590`、`0x14000ceb0`、`0x14000d250`、`0x14000d3c0`、`0x14000dee0`、`0x14000e3a0`、`0x14000ec60`、`0x14000f350`、`0x14000f6b0`、`0x1400101c0`、`0x140011400`、`0x140011510`）
  - 本轮 Deep `native_function_pseudocode`：`FUN_14000f350` `ev_c3ade98785076edb8e3de9186f507b4f0792fb8111e58949d8a28796debd20e8`（135 行）、`FUN_140001140` `ev_f1223e7a10666c8b5536481bd06c56c169d3a2bae7ca1c58d5908cf74e1d7529`（85 行）、`FUN_14000f6b0` `ev_4d1a0a38533ac390abfc0274548699ca6df6979fe89a3ca2ebd5ab5042f65583`（432 行）、`FUN_14000ec60` `ev_5395e0022f4085f625eb1703f4f2742599f28e02c676f0975d370880ad65a065`（283 行）——均为 hostfxr/.NET apphost 启动链，无业务规则。
- 本次（Deep 复核轮）`TPDP Battle Helper.dll`（托管目标 `t_86ef9e85a885`）：
  - `ev_5c1de8edc25f9bce99a2005f620183715facb90f3425036aae426edb707da2f2` — 全量 ILSpy 反编译 2,562 行（覆盖全部 20 类型；含 App/GameHook/MainWindow/Pages/ElementalType/StyleDexEntry/SkillDex/PuppetDex 等）
  - `ev_04cccdd56265f83e2f8091f34b3f2c35c16b40a8019d0d4e9cd3dfafbcb6ecb5` — `PageBattleMove` 逐类型 ILSpy 576 行（`Loop` 全零门控、`SetPlayerSkills` 0.8w/0.23h/0.055h、`ReplaceEffectivenessImage` 精确相等映射）
  - `ev_b93ff376b201df4c4677f19dc06f6ed914de45db9a0f83244a169c27a8067623` — `PageBattleMain` 逐类型 ILSpy 683 行（类型图标 0.6w/0.1w/0.02h/0.1h、弱点面板 0.2h、图标 0.25w/0.05w、能力值分母与颜色、标签/条 margin 递增 0.035h）
  - `ev_c4e569735cbe6dd6ba71677e18bae245df6e4cdbb05ae1a730aa52838ba58f26` — `PageOverworld` 逐类型 ILSpy 123 行（0.85w、0.02h、补零 3 位、`Content/Map/Map{text}.png` 与 `map_unknown.png` 回退）
  - 只读 XAML 证据：原版 CN-Fixed 源码树中的 `MainWindow.xaml`（仅 Frame）、`Views\PageBattleMain.xaml`（35–78 行能力值标签/条与对齐）、`Views\PageBattleMove.xaml`（35–38、55–57 行技能图标贴边对齐）、`Views\PageOverworld.xaml`（minimap/编号）
- 本轮复核 `native_function_pseudocode` 对 DLL 托管方法 `0x40232C`（`GameHook.Init` RVA `0x232C`）仍报 `Ghidra could not disassemble code at this address`；托管逻辑仍以 ILSpy + 元数据 RVA/VA 为准。
- 本轮（Deep 复核轮，重新打开 exe + DLL）证据：
  - exe `native_strings_find`：`ev_6d8f807c7a1b5be8986160ad7689e0c7d13359de97e9dfb5ebfd158c7233a536`（`battle_flag` 0）、`ev_39ec7bb2616aaf6e02e49acc458e41a6436b7eea26044ca19e9c1bb6fc070300`（`TPDP` 6，含 `0x140024180` 引用自 `0x14000f378`）、`ev_9ab86c50825682377fd3be4c4254a1c4914e9dd13600605643b6b1b879902be4`（`AppSettings` 0）、`ev_43fefebfac46318ec1321cdf1a71db6fcc5301630eccfaad62c2bb181b86064f`（`windowName` 0）、`ev_1a9bd239003acd3c6db4c3f63a699a1ea3096d2477fd233deaaba0b006447323`（`MainWindow` 0）、`ev_9690f76e4834cd8d270d20b7ded13c5acbb4cb36a1f6afd05a8cc58ccea9ac61`（`ElementalType` 0）、`ev_1805d5d953b301d972e1439c5bea832c338e32588ab4725aaa37232e915ce217`（`hostfxr` 7）、`ev_34401de312872e25c2211cf94401ed9ab6181c2915ee308e4a8911a832101caa`（`dll` 25）。
  - exe `native_function_pseudocode`（Deep/Ghidra）：`ev_e5d5058232396bd7cc7356821e99cf6bd172e92e8898172e8c0090d0b5c87d9a`（`FUN_14000f350` 135 行）、`ev_cb21bdecbe5d7175c1ba67fb9c7cafa840d3a641f21b04db04ec2e72d59040bb`（`FUN_140001140` 85 行）、`ev_1194d295af69b66dbf66e57bc6683c647d89086a7127c427bf5cd4a20fb06d95`（`FUN_14000f6b0` 432 行）、`ev_e15d72465bdf151626ecaac2dad0d16b71a9fceef6738d9ffd3919d37f6ceaeb`（`FUN_14000ec60` 283 行）、`ev_68209db5b4f5529c55d2d554e4573327f83e9e4e7dd08367e8da8532b10cc5dc`（`FUN_14000e3a0` 239 行）。
  - DLL `native_strings_find` / `native_bytes_find`：`ev_64e47b969ccc8e29a7a605d123c56d6eeb7b73596b32bd8b1de18b2272aa6b13`（`battle_flag` 0）、`ev_35b92d013373025bb36ca97c09d96cf29eb1f4878afb24f134e2b6932cb4d635`（设置/消息正则 0）、`ev_dee350c137bb02f3cbfdf38a6d406fc743f25b14cb8cec3e1ef10ba5f5b2b8b1`（`Settings` 0）、`ev_2b2d943f3e059e87b77aaf8483002ed9056beb30b453d380dff65afac27ac232`（`TPDP` 5 条 `.rsrc`）、`ev_0c11d5951f8cf0b2d3759d871d41693d91a203b2631883a860c916bdc4b3060a`（UTF-16 `battle_flag` VA `0x40B164` / 文件偏移 `0x9364`）。
  - DLL 托管：`ev_51ab081ef40ba90e551f11d0fa6fa1fa91d96291942a929995b953ccfb1a6e7e`（`managed_members_list` 20 类型 / 122 方法 / 118 IL 体 / 226 字段）、`ev_83d6e5d6a4d896544248b81f12c69c8e2cbcded6f7be896fb773fa2a5a3b85af`（ILSpy 第 0–1199 行）、`ev_1cacff6464bf4ad287576e19a0de998a16452e9973c3dc4602d66d14852b98a4`（ILSpy 第 1200–2561 行）。
  - 本轮 `native_function_pseudocode` 对 DLL 托管方法 `0x40232C`（`GameHook.Init`）和 `0x4051F8`（`PageBattleMove.ReplaceEffectivenessImage`）均报 `Ghidra could not disassemble code at this address`。
- 本轮（§0.4，重新打开 exe + DLL）新增证据：
  - `ev_1f88a7ba4d4d6fb6b6248a2a7e0e496519cdcad7f9af85ff443138f5b58ebcc4` — exe `native_strings_find` 默认 literal 正则（0 条，因按字面量搜索）。
  - `ev_072617c099298691d6543b6376dbfee9497a4ddee4f4d5a48869adcc0d5c1d1a` — exe `native_strings_find` regex 48 条（`TPDP Battle Helper.dll` `0x140024180` 引用自 `0x14000f378`、`hostfxr.dll` `0x14001d0d0` 引用自 `FUN_140001140`/`FUN_14000e3a0`/`FUN_14000ec60`/`FUN_14000f6b0` 及 apphost 诊断/rsrc）。
  - `ev_a5bcbd9e658db6e62e8b6b60595dea8dc2f091e1c654e85bfb06caa6dcd87792` — exe `native_strings_find` literal `TPDP Battle Helper.dll` 3 条（`.data` `0x140024180` + `.rsrc` 2 条）。
  - `ev_c3ade98785076edb8e3de9186f507b4f0792fb8111e58949d8a28796debd20e8` — `FUN_14000f350` 135 行（绑定名转 UTF-16 + 32 字符标记比较）。
  - `ev_f1223e7a10666c8b5536481bd06c56c169d3a2bae7ca1c58d5908cf74e1d7529` — `FUN_140001140` 85 行（解析/加载 `hostfxr.dll`）。
  - `ev_4d1a0a38533ac390abfc0274548699ca6df6979fe89a3ca2ebd5ab5042f65583` — `FUN_14000f6b0` 432 行（apphost 主加载并转发 `hostfxr_main*`）。
  - `ev_5395e0022f4085f625eb1703f4f2742599f28e02c676f0975d370880ad65a065` — `FUN_14000ec60` 283 行（查找 `hostfxr.dll`）。
  - `ev_d4c6b0b79b9ec2327425816ef290676187f8b1a10e0062c6e72a9aab5ffa722b` — `FUN_14000e3a0` 239 行（挑选最新 fx resolver 版本子目录）。
  - `ev_08fd555815cd098a3f95fdb68e80aed68df7dd43e78d2480c864eb16f478d0ab` — DLL `managed_members_list` 20 类型 / 122 方法 / 118 IL 体 / 226 字段（本次重跑）。
  - `ev_faba67cb77ec539644522c3b6f7d6eeec73625d67a56311eaa774b2b129c4091` — DLL 全量 ILSpy 第 0–1999 行（共 2,562 行）。
  - `ev_3eed27b4cce1871db4fe149c3187fdfaa669580e2c37dfc4e5d36499772e0526` — DLL 全量 ILSpy 第 2000–2561 行。
  - `ev_00b0a974d5b4cbc24730065055a9384a84c4d2bd4231285cf02447541729578c` — `PageBattleMain` 逐类型 ILSpy 683 行（本次重读）。
  - `ev_74ad3e6b4d45cf037bfac48da26aa3bd53c8d68a84053edd7a6fbc514f7bdcd6` — `PageBattleMove` 逐类型 ILSpy 576 行（本次重读；`Loop` 的 `(num8 | flag5) & flag3 & flag2` 与 `SetPlayerSkills(puppetEntity2, ...)`）。
  - `ev_32ae3d1d1b88a9a1e1809929d60c4f6674bf5a6f19ba36d84becf92a65f9d0f1` — DLL `native_strings_find` literal `battle_flag` 0 条（数据段限制，托管字符串在 `.text`）。
- 原版 CN-Fixed 源码树：`TPDP-Battle-Helper.CN-Fixed-src\TPDP Battle Helper\`（`MainWindow.xaml`、`Views\PageBattleMain.xaml`、`Views\PageBattleMove.xaml`、`Views\PageOverworld.xaml`，只读参考；确认页面背景/侧栏宽度/对齐）
- 原版数据文件：`Config/AppSettings.toml`、`Config/Puppets.xml`、`Config/Skills.xml`、`Resources/` 下 PNG、`Content/Map/Map*.png`

### 10.1 本轮（§0.5）重新反编译证据

- `ev_8c6ed93f946dd39e08d733c8268d75d5bd1d887a30cccc44aea21131750219e9` — `TPDP Battle Helper.exe` `native_strings_find` 54 条（`TPDP Battle Helper.dll` `0x140024180` 引用自 `0x14000f378`/`sub_14000f350`；`hostfxr.dll` `0x14001d0d0` 引用自 `sub_140001140`/`sub_14000e3a0`/`sub_14000ec60`/`sub_14000f6b0`；`hostfxr_main*` 引用自 `sub_14000f6b0`）
- `ev_c3ade98785076edb8e3de9186f507b4f0792fb8111e58949d8a28796debd20e8` — Deep `native_function_pseudocode` `FUN_14000f350`（135 行）
- `ev_f1223e7a10666c8b5536481bd06c56c169d3a2bae7ca1c58d5908cf74e1d7529` — Deep `native_function_pseudocode` `FUN_140001140`（85 行）
- `ev_4d1a0a38533ac390abfc0274548699ca6df6979fe89a3ca2ebd5ab5042f65583` — Deep `native_function_pseudocode` `FUN_14000f6b0`（432 行）
- `ev_5395e0022f4085f625eb1703f4f2742599f28e02c676f0975d370880ad65a065` — Deep `native_function_pseudocode` `FUN_14000ec60`（283 行）
- `ev_d4c6b0b79b9ec2327425816ef290676187f8b1a10e0062c6e72a9aab5ffa722b` — Deep `native_function_pseudocode` `FUN_14000e3a0`（239 行）
- `ev_e6995a4678adbb7dbb97e934a56ca3d2db3af2cc0b9d99bc19fe865ff345028a` — `TPDP Battle Helper.dll` `native_strings_find` 名称/设置/消息正则 0 条（数据段限制）
- `ev_472372bcb00ec72204ea6106a10cdc31021207d89866a811717c0fc83b6b9169` — Deep `native_function_pseudocode` DLL 入口 `0x410A82`（`_CorExeMain()`）
- `ev_aab316e707d399fde4f4836756aa10574397c74ed0323679a528e5c8d66754d4` — DLL `managed_members_list` 20 类型 / 122 方法 / 118 IL 体 / 226 字段
- `ev_2c27d7d8ec017dfb5fcff7647f344f2543b248e068189261053158d3d693bdfd` — DLL 全量 ILSpy 2,562 行
- `ev_38e60438ef773484b146fe2af16e6b83ce688d77941fc46a3748c8d3c477073b` — `PageBattleMain` 逐类型 ILSpy 683 行
- `ev_cced5b72a77a4dc94c772c4bb8c8ed7a216acadb09efbb0b4ec9673e40c26718` — `PageBattleMove` 逐类型 ILSpy 576 行
- `ev_bcfe036429828034969be3a6e2a784bd12e20b1a73af58ad722567e19386a437` — `PageOverworld` 逐类型 ILSpy 123 行

重制版实现与单元测试：`app/src/data.rs`（属性表/分类/技能倍率/配置/刷新公式/统计公式）、`app/src/game.rs`（状态读取/页面规则/贴靠几何）、`app/src/win.rs`（Win32 窗口与内存）、`app/src/main.rs`（交互/自动跟随/自检）、`app/src/ui.rs`（侧栏绘制）。
