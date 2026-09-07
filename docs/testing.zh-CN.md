# 实机测试与日志收集

## 本轮：1.0.3 加载健壮性回归（提前观测已通过，兜底未触发）

2026-09-07 维护者完成以下三次启动并反馈视觉未发现问题。日志、归档配置和 ME3 加载器
日志的哈希均已核对；全部 14 次受管 PQ/SDR 提交成功。后两次确实未使用 early/initializer，
但分别在 14/12 ms 已捕获工厂、663/577 ms 捕获交换链，早于目标扫描结束；因此本轮通过
的是**提前观测与正常创建捕获路径**，不是尚未触发的 `LATE CAPTURE` 兜底。

| 已归档测试 | 结果 |
| --- | --- |
| `20260907-003353-v103-early-toggle` | 推荐加载设置、菜单开关、2 次 PQ／1 次 SDR 恢复成功。 |
| `20260907-003553-v103-late-toggle` | 无两项加载设置，启动恢复早于菜单，2 次 PQ／1 次 SDR 恢复成功。 |
| `20260907-003916-v103-late-reload-windowed` | 启动恢复、普通窗口化重建缓冲、双屏移动、系统 HDR 状态识别正常，5 次 PQ／3 次 SDR 恢复成功。 |

第三次主屏系统 HDR 关闭期间，游戏 HDR 配置在 48286 ms 被写为关闭；系统重开后，
游戏设置于 61334 ms 重新开启才提交 PQ。该段不单独证明“全程保持游戏 HDR 开启的同屏
自动恢复”；副屏关闭 HDR 后移回 HDR 主屏则有保留请求下的自动恢复证据。
`observations.txt` 仍为空模板，视觉结论来自维护者本轮反馈，不声称拥有逐项观察记录。

详细核对见 [可行性分析](feasibility-analysis.zh-CN.md)。无需重复已通过的三次测试，也不必
立即请 AMD 测试者重复。以下步骤保留供后续复现；日常使用请还原 early + initializer。

### 准备与收集

1. 完全退出游戏。使用当前工作树 `dist/EldenRingWindowedHDR-1.0.3.zip` 中的 DLL 和 INI，
   `mode = windowed_hdr`；将测试用 `.me3` 的 DLL 路径指向 **1.0.3**。仅替换 initializer
   名称而继续指向旧 DLL，不会加载本次改进。保持离线，不改游戏 EXE 或存档。
2. 复制一份自己的启动配置用于测试，保留其他 MOD 的现有设置；每次仅改变 HDR MOD
   那一项的两个加载设置。不要对其他 MOD 全局删除 initializer。
3. Windows HDR 开启，先用此前已验证的无边框模式。每次退出后，**先收集，再改配置或
   启动下一次游戏**。DLL 日志每次启动覆盖，不必手动删除。填写 `observations.txt`。

在当前工作树执行以下命令；路径变量请改为本次实际加载路径，标签依次使用表中的值：

```powershell
$TestDllLog = '实际的1.0.3目录\natives\EldenRingWindowedHDR.log'
$TestProfile = '实际使用的测试启动配置.me3'
$TestGameExe = '实际启动的游戏目录\eldenring.exe'
.\scripts\collect-logs.ps1 -LogPath $TestDllLog -Label 'v103-early-toggle' -GameExePath $TestGameExe -ProfilePath $TestProfile
# 如果已知本次 ModEngine3 日志路径，可另加 -LoaderLogPath '实际的ModEngine3日志路径'
```

脚本核对日志版本，归档 DLL 日志、INI、系统信息，并保存 `launch-profile.me3` 与可选的
`modengine3.log`，记录这些文件的时间和 SHA-256。附带配置反映的是收集时内容，而非自动
证明它就是启动时内容，因此不要先改配置。省略 `-GameExePath` 可依赖 DLL 的运行时
指纹，但本轮请尽量填写。归档可能含本地用户名、路径和其他 MOD 配置；公开反馈前可脱敏。

### 三次启动

| 标签 | 加载设置 | 操作与预期 |
| --- | --- | --- |
| `v103-early-toggle` | HDR 项放后面，同时保留 `load_early = true` 与 `initializer = { function = "elden_ring_windowed_hdr_init" }` | 无边框下开启 → 关闭 → 开启 HDR；应正常 HDR → SDR → HDR，无灰雾/过曝；保持 HDR 开启退出。 |
| `v103-late-toggle` | HDR 项仍放后面，只删除该项的 `load_early` 和 `initializer`，模拟此前失败配置 | 先记下启动恢复状态；打开设置页检查是否可选，执行关闭 → 开启。若初始为关，改为开启 → 关闭 → 开启。画面应正确切换；保持 HDR 开启退出。 |
| `v103-late-reload-windowed` | 与第二次相同 | 不打开设置页先观察恢复；再切普通窗口化，测试 HDR 开关、Alt+Tab，以及当前屏 Windows HDR 关闭 → 开启（每步等约 2 秒）。Windows HDR 关闭应恢复 SDR，重开应恢复 HDR；如有第二屏，可再移动一次。 |

若第二次仍灰显、画面异常或崩溃，停止本轮，收集已有日志即可，不必继续第三次。
若第二/三次只有启动状态没有恢复，也要如实记录，不要用手动开启后的画面代替启动恢复。
过晚加载时，游戏可能在 MOD 接管前已经清掉保存值；这与“恢复后仍不能打开 HDR”要区分。
测试后还原正常的 early + initializer 配置。

### 日志判定（由 Agent 检查即可）

- 每份首行为 1.0.3；被动 DXGI/AGS 导入安装先于哈希/目标解析，游戏 Hook 全套通过。
- 正常 early 组应记录显式 initializer 成功。`factory_captured=false` 的初始化快照本身不算
  故障，之后必须看到正常工厂/交换链捕获或成功的晚捕获链。
- 晚组可能因提前安装观测已经捕获到创建过程，**没有 `LATE CAPTURE` 不等于失败**。
  若没有触发晚捕获，只能证明时序改进有效，不能宣称补捕获分支已经实机覆盖。
- 若触发补捕获，应看到 `LATE CAPTURE: attached`，历史标签为 unknown；随后成功的
  SDR 基线日志含 `hdr_ready=true`，或外部成功 SDR 提交与 Present 使候选重新检查。
  不得在基线未知时直接出现内部 HDR override 或受管 PQ。
- HDR/SDR 受管调用均成功；窗口变化与 Windows HDR 热切换仍按 Advanced Color 当前模式
  恢复。单次“基线未就绪”的暂时拒绝要结合后续恢复判断，不能仅搜索到错误单词就判失败。
- `attachment rejected`、持续 `baseline pending`、未知外部 Hook 或 failed 锁存需要保留
  原因；安全拒绝不是实机 HDR 验收通过。

## 已完成的关键基线

2026-08-30 已完成 0.3.0 至 0.5.0 的分层测试：

| 版本与日志 | 已确认结果 |
| --- | --- |
| 0.3.0 `20260830-200213-v030-unlock-borderless-hdr-transition` | 真正 HDR 行可解锁，实时配置 `+0x1B` 能 `0→1→0`，但画面仍为 SDR。 |
| 0.4.0 `20260830-210635-v040-emulate-borderless-hdr-transition` | 内部 `effective_actual=true`，画面发灰；关闭后内部状态和 SDR 画面恢复。 |
| 0.5.0 `20260830-215204-v050-borderless-hdr-pq-sync` | 开启时内部 HDR 与 Present 前 PQ 均成功，用户确认画面为正常 HDR；关闭时恢复 `G22/P709`，画面为正常 SDR。 |

0.5.0 日志中的关键闭环是：

```text
graphics-config apply ... destination+0x1B=0->1
HDR backend ... native_actual=false, effective_actual=true, override=true
managed SetColorSpace1 before Present ... transition=enable_hdr_pq ... success=true
graphics-config apply ... destination+0x1B=1->0
managed SetColorSpace1 before Present ... transition=restore_previous ... success=true
```

这已经确认无边框 HDR 的核心渲染与颜色空间路径在当前 NVIDIA 测试机上可行。0.6.0 的测试
目标不再是重复证明 PQ，而是验证：

1. 游戏自己的 HDR 开关能否在窗口态跨启动保留；
2. 新的公共可用性覆盖是否会阻止启动/设置页初始化把已载入值压回关闭；
3. 同一路径能否用于普通“窗口化”，而不只用于“无边框窗口化”。

上述 0.6.0 测试已于 2026-08-31 全部完成：

| 日志 | 结果 |
| --- | --- |
| `20260831-054033-v060-borderless-toggle-regression` | 无边框正常 HDR/SDR 开关，PQ 与恢复均成功。 |
| `20260831-054124-v060-borderless-persist-on-write` | 无边框以 HDR 开启状态正常退出。 |
| `20260831-054302-v060-borderless-persist-on-reload` | 打开设置页前自动恢复 HDR，随后关闭并恢复 SDR。 |
| `20260831-054516-v060-borderless-persist-off-reload` | 保存关闭状态后重启未误启 HDR，选项仍可操作。 |
| `20260831-054654-v060-windowed-persist-on-write` | 普通窗口化正常开启 HDR，并以开启状态退出。 |
| `20260831-054834-v060-windowed-persist-on-reload` | 普通窗口化自动恢复 HDR，随后关闭并恢复 SDR。 |

六份 DLL 日志均通过目标 EXE 哈希、Hook、候选条件和 HRESULT 检查，维护者确认视觉结果全部
符合预期。详细审计见 `final-audit.zh-CN.md`。以下矩阵保留作为复现和后续硬件回归流程。

## 当前 `windowed_hdr` 持久化与候选方案

使用：

```ini
[HDR]
mode = windowed_hdr
```

该模式不会打开、解析、复制或修改 `ER0000.sl2/.co2`。游戏仍负责读写自己的 HDR 设置；MOD
只覆盖 `FUN_140953A10` 的窗口态可用性结果。定向 Ghidra 分析确认该函数只有两个直接调用者：

- 真正 HDR 行的灰显谓词；
- 设置页初始化函数 `FUN_14093D730`。后者在 HDR 不可用时会把已载入的 HDR 值同步为当前
  “实际状态”，窗口态下通常就是关闭。

原生全屏结果始终透传。原生结果为假时，活动交换链必须同时满足以下条件才会被判定可用：

- `R10G10B10A2_UNORM`；
- 至少 2 个缓冲；
- `FLIP_SEQUENTIAL` 或 `FLIP_DISCARD`；
- 真实窗口态，未进入独占全屏；
- 输出连接到桌面，Windows DisplayConfig 当前活动模式为 HDR；
- `CheckColorSpaceSupport(PQ)` 含 `PRESENT`。

1.0.0 还把输出 `BitsPerColor >= 10` 作为硬条件。一台 AMD 测试机随后证明 Windows 可以在
活动输出为 8 bpc 时继续报告 PQ，并且旧门槛会成为唯一拒绝原因；同一电脑改为 10 bpc 后
全部 API 状态转换成功。1.0.1 因此继续要求游戏交换链为 10 位，但把输出线缆位深降为日志
中的质量信息：低于 10 bpc 时允许 HDR，并警告最终精度可能降低、色带可能增加。1.0.2 又以
DisplayConfig 的 `activeColorMode=HDR` 取代可能陈旧的 `GetDesc1.ColorSpace` 作为系统热状态；
后者仍保留为诊断信息。

因此无边框与普通窗口化使用同一受保护路径。启动时配置复制观察器可能还没有看到菜单值；
此时只有游戏后端自己的已确认“请求 HDR”位为真，才允许进入内部 HDR。用户操作菜单后，
仍要求菜单配置与后端请求一致。

## 1.0.1 的 8 bpc 与活动输出变化回归（已完成两组）

维护者于 2026-09-04 使用真正的 1.0.1 DLL 完成前两组测试：

- `20260904-033349-v101-8bpc-hdr-output-move`：日志 SHA-256
  `03842844097ABBC650753CE6AD8AD9597FF04F1F89FFD9B1B00F9A6F22C12F47`。窗口进入
  `\\.\DISPLAY1` 后记录到 8 bpc/PQ、候选 `eligible=true` 和一次精度警告；游戏 HDR
  `开启→关闭→开启` 对应两次 PQ 提交与一次 SDR 恢复，HRESULT 全部成功。两台 HDR 显示器间
  多次移动均推进 revision，维护者确认画面全部正常；
- `20260904-033848-v101-mixed-output-hot-change`：日志 SHA-256
  `D65378D8FEC7B4144A1E6B7C5DF827D3D70616C42A7AFA6E963DE9C775FFA10C`。从 HDR 显示器
  移到 SDR 显示器时，日志得到 `PQ→G22/P709`、候选 `true→false` 和成功 SDR 恢复；移回后
  得到 `G22/P709→PQ`、候选 `false→true` 与成功 PQ 重提交，视觉也符合预期。

第二组同时暴露了一个更精确的失败：在**同一显示器**原地关闭 Windows HDR 后，约 35 秒内
没有输出环境变化事件；即使 62.739 秒发生 `ResizeTarget`，`IDXGIOutput6::GetDesc1` 仍报告
旧的 PQ，MOD 继续输出 HDR 像素，DWM 进入 SDR 后因此过曝。相反，在 SDR 显示器开启 Windows
HDR 时，`GetDesc1` 又可继续报告旧的 G22/P709，MOD 因此不重新启用 HDR。所有 DXGI 调用本身
都成功，故障不是颜色空间提交失败，而是把可滞留的 DXGI 输出描述当成了系统热状态。

AMD 第三组因测试者暂时无空尚未执行；它仍是独立的跨硬件视觉验证，不影响当前 NVIDIA
环境中的 1.0.2 热切换结论，也无需频繁催促测试者。

## 1.0.2 的 Windows HDR 热切换修复（已完成）

1.0.2 保留 1.0.1 的 8 bpc 放宽和 500 ms 限流，但把活动 GDI 输出映射到当前 DisplayConfig
target，并优先读取 `DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO_2` 的 HDR/SDR/WCG 活动模式；
旧 Windows 只在 v2 明确不受支持时退回 v1；v1 的 `wideColorEnforced` 会被当作 WCG 而拒绝。
`GetDesc1` 色彩空间继续写入日志，但不再单独决定 HDR 资格。本地 ABI、状态解释、陈旧 DXGI
对照和真实桌面探针均已通过。

维护者于 2026-09-04 使用正式 1.0.2 DLL 完成了
`20260904-131037-v102-windows-hdr-hot-change`；日志 SHA-256 为
`BC8845FE8F421B2EB086F2B13EA5E957D5D730A450204AA6D6676973A3A79B41`。目标为已知
App Ver. 1.17／文件版本 2.7.0.0，SHA-256
`D1A84083C6C7C7902162FF098F7D86812839AA6B3575959398857E539C488134`。日志给出两组关键
反例：

- `\\.\DISPLAY2` 关闭 Windows HDR 后，原始 DXGI 仍保持 PQ/10 bpc，但 Advanced Color 从
  HDR 变为 WCG、候选转为 `eligible=false`，随后成功执行 `restore_previous` 到 G22/P709；
  重新开启后 Advanced Color 恢复 HDR，PQ 重提交成功；
- 窗口移到 `\\.\DISPLAY1` 时正常恢复 SDR；在该 8 bpc 输出开启 Windows HDR 后，原始 DXGI
  仍保持旧 G22/P709，但 Advanced Color 变为 HDR、候选转为 `eligible=true`，出现预期的
  8 bpc 质量警告并成功执行 `enable_hdr_pq`。

三次 PQ 提交和两次 SDR 恢复的 `HRESULT` 均为 `0x00000000`，日志没有兼容失败、`SAFETY`、
设备移除或颜色空间所有权冲突。维护者明确反馈整个测试视觉未发现问题；归档目录中的
`observations.txt` 模板没有填写，因此视觉结论来自本轮直接反馈，而不是该文件。

以下步骤保留为后续版本复现同一回归的方法：

1. 在主显示器开启 Windows“使用 HDR”，让游戏以无边框/窗口态 HDR 启动；
2. 不移动窗口，关闭该显示器的 Windows“使用 HDR”，等待至少 3 秒；画面应恢复正常 SDR，
   不得过曝；
3. 重新开启“使用 HDR”，等待至少 3 秒；HDR 应自动恢复；
4. 把窗口移到当前未使用 HDR 的副显示器，确认正常 SDR；再为副显示器开启明确的“使用 HDR”
   开关，而不是仅开启“自动管理应用的颜色”，确认 HDR 自动恢复；
5. 正常退出并收集为 `v102-windows-hdr-hot-change`。

预期关键日志为：

```text
AdvancedColor=v2(... active_mode=2 [HDR], hdr_active=true ...)
active output environment changed (... DXGI_color_space=12 [HDR10/PQ], AdvancedColor=... active_mode=0 [SDR], hdr_active=false ...)
... windowed candidate check: eligible=false ...
managed SetColorSpace1 before Present: ... transition=restore_previous ... success=true
active output environment changed (... AdvancedColor=... active_mode=2 [HDR], hdr_active=true ...)
managed SetColorSpace1 before Present: ... transition=enable_hdr_pq ... success=true
```

原始 `DXGI_color_space` 在上述两次变化中保持旧值也可以接受；真正应随 Windows 开关变化的是
`AdvancedColor.active_mode` 与 `hdr_active`。若副显示器只报告 `active_mode=1 [WCG]` 且
`HDR_user_enabled=false`，MOD 保持 SDR 是正确行为，说明 Windows 没有在该输出上真正启用 HDR。

使用正式 1.0.2 DLL、默认 `mode = windowed_hdr`。收集时务必提供游戏 EXE：

```powershell
.\scripts\collect-logs.ps1 `
  -LogPath '<实际 ModEngine3 MOD 目录>\natives\EldenRingWindowedHDR.log' `
  -Label 'v102-windows-hdr-hot-change' `
  -GameExePath '<实际游戏目录>\eldenring.exe'
```

脚本会先检查日志首行的 MOD 版本是否与当前 `Cargo.toml` 一致，再复制同目录 INI 并创建
`observations.txt`；它还会把源日志路径、最后写入时间、SHA-256 和日志报告的 DLL 路径写入
`system.txt`。

## 1.0.0 原发布候选快速复核（已完成）

1.0.0 只改变公开名称、文件名、initializer 名称、缺省配置和打包方式，HDR 状态机未改；但
正式发布前仍应对**最终 ZIP 中的实际 DLL/INI/.me3 组合**做一次短回归。测试时不要同时加载
旧 `EldenRingBorderlessHDR.dll`，也不要手工修改发布 INI。

### 第 1 次：新默认值与无边框开关

1. Windows HDR 开启，以“无边框窗口化 + HDR 关闭”启动；
2. 打开 HDR 设置页，确认选项可选择；
3. 开启 HDR，确认画面为正常 HDR；再关闭，确认恢复正常 SDR；
4. 再次开启 HDR 并正常退出；
5. 收集为 `v100-rc-borderless-default-toggle`。

日志应以 `EldenRingWindowedHDR 1.0.0` 开头，并包含：

```text
configuration: mode=windowed_hdr
initialization completed successfully
managed SetColorSpace1 before Present ... transition=enable_hdr_pq ... success=true
managed SetColorSpace1 before Present ... transition=restore_previous ... success=true
```

### 第 2 次：持久化与普通窗口化

1. 再次启动，在打开设置页或加载角色前等待标题界面稳定；
2. 确认 HDR 已自动恢复，且画面正常；
3. 切换到普通“窗口化”，确认 HDR 仍正常；若方便，可在两台均开启 HDR 的显示器间移动；
4. 打开设置页，关闭 HDR，确认恢复正常 SDR，然后正常退出；
5. 收集为 `v100-rc-persist-windowed`。

### 第 3 次：Windows HDR 关闭时的安全回退

1. 退出游戏后，在 Windows 中关闭目标显示器的 HDR；
2. 启动游戏并打开 HDR 设置页；
3. 确认 HDR 选项不可选择，画面保持正常 SDR，没有异常色彩；
4. 正常退出，收集为 `v100-rc-windows-hdr-off`；
5. 测试完成后按需恢复 Windows HDR。

维护者已完成上述三次快速复核并报告全部符合预期。该结论对应加入跨版本动态解析之前的
1.0.0 DLL；HDR 状态机没有改变，但内部 Hook 地址的取得和验证方式已经改变，因此仍需执行
下一节的兼容层短回归。

## 1.0.0 跨版本解析器短回归（已完成）

以下流程保留用于以后复现。维护者不仅在 App Ver. 1.17 上确认“动态解析得到的目标”和原
固定地址路径行为一致，还安全回退完整游戏环境并在 App Ver. 1.16.2 上重复了同类测试。
不要修改游戏 EXE，也不要为了制造失败路径使用十六进制补丁。

本轮实际结果如下：

| 日志目录 | 结果 |
| --- | --- |
| `20260831-184648-v100-compat-117-borderless-resolve` | 1.17 唯一解析闭环通过；无边框 `HDR→SDR→HDR`，两次 PQ 与一次 SDR 恢复成功 |
| `20260831-184836-v100-compat-117-persist-windowed` | 1.17 打开设置页前自动恢复 HDR；切换普通窗口化并重建缓冲后 PQ 重提交成功；SDR 恢复成功 |
| `20260831-190000-v100-compat-116-borderless-resolve` | 1.16.2 唯一解析闭环通过；无边框 `HDR→SDR→HDR`，两次 PQ 与一次 SDR 恢复成功 |
| `20260831-190104-v100-compat-116-persist-windowed` | 1.16.2 打开设置页前自动恢复 HDR；关闭后 SDR 恢复成功 |

四份日志的内部 Hook 汇总项全部为 `true`，受管 `SetColorSpace1` 全部返回
`HRESULT=0x00000000, success=true`，没有 `COMPATIBILITY FAILURE`、安全回退、`SAFETY`、
设备移除或冲突。维护者确认四次视觉观察全部正常，并说明 1.16.2 的测试方法与 1.17 相同。
四次均同时加载 UnlockTheFps，Alt+Tab 未出现问题。只有第一份 `observations.txt` 部分填写；
其他视觉结论来自维护者交付日志时的明确说明，原始日志本身只证明内部状态与返回码。

### 第 1 次：1.17 已知指纹、无边框开关

1. 使用当前最终发布包和缺省 `mode = windowed_hdr`；不要同时加载旧版 DLL；
2. Windows HDR 开启，以“无边框窗口化 + HDR 关闭”启动；
3. 打开 HDR 设置页，开启 HDR，确认画面正常；
4. 再关闭 HDR，确认立即恢复正常 SDR；
5. 再次开启 HDR 并正常退出，以便第 2 次验证启动恢复；
6. 收集为 `v100-compat-117-borderless-resolve`。

除既有 Hook/PQ 日志外，本次必须包含以下兼容层闭环：

```text
COMPATIBILITY: recognized App Ver. 1.17 / file version 2.7.0.0
COMPATIBILITY: common HDR availability signature matches=1 (0x00953A10)
COMPATIBILITY: common HDR availability direct callers=2
COMPATIBILITY: HDR menu-gate caller candidates=1 (0x00962B30)
COMPATIBILITY: HDR menu-gate vtable RVA=0x02B152C8 ... executable LEA references=4
COMPATIBILITY: graphics-config apply signature matches=1 (0x0025C780)
COMPATIBILITY: HDR backend actual-state signature matches=1 (0x01E9F4D0)
COMPATIBILITY: all resolved RVAs and semantic checks match the known App Ver. 1.17 ... profile
COMPATIBILITY: target bundle resolved ...
```

同时应有 `hdr_backend_experiment=true`、开启 PQ 成功与恢复 SDR 成功；不得出现
`COMPATIBILITY FAILURE`、`safe compatibility fallback` 或新的 `SAFETY`。

### 第 2 次：启动持久化与普通窗口化

1. 再次启动，不打开设置页、不加载角色，等待标题界面稳定；
2. 确认 HDR 自动恢复且画面正常；
3. 切换到普通“窗口化”，确认 HDR 仍正常；
4. 打开 HDR 设置页关闭 HDR，确认恢复正常 SDR 并退出；
5. 收集为 `v100-compat-117-persist-windowed`。

收集日志时务必传入 EXE 路径，例如：

```powershell
.\scripts\collect-logs.ps1 `
  -LogPath 'D:\你的Mod目录\natives\EldenRingWindowedHDR.log' `
  -Label 'v100-compat-117-borderless-resolve' `
  -GameExePath 'I:\backup\艾尔登法环\有DLC-1.17-1.17\steamapps\common\ELDEN RING\Game\eldenring.exe'
```

如果实际 ModEngine3 启动的是另一个安装目录，应把 `-GameExePath` 改成**实际启动的**
`eldenring.exe`，不要为了方便填备份路径。即使漏传该参数，DLL 日志自身仍含文件大小、
SHA-256 和解析结果，但最终发布证据应尽量同时保存收集脚本记录。

### 1.16.2 首次实机验证（已完成）

维护者可安全离线启动完整 App Ver. 1.16.2 环境，因此直接用正式功能模式
`mode = windowed_hdr` 重复两次 1.17 流程。日志识别 1.16.2，解析结果分别为
`0x00952870`、`0x00961A00`、`0x02B12248`、`0x0025C7B0` 与 `0x01E9D6D0`，没有失败或
冲突；无边框开关、启动恢复、窗口态 SDR 恢复及视觉结果均通过。功能模式包含完整解析、
Hook 和受管 PQ 状态机证据，因此无需再补一份只读 `observe` 启动才能确认该已知版本。

## 0.6.x 历史矩阵测试前准备

- 复核历史证据时使用相应 0.6.x 包，并确认日志首行为 `EldenRingBorderlessHDR 0.6.1` 或
  `EldenRingBorderlessHDR 0.6.0`；
- Windows“使用 HDR”保持开启；
- INI 设置为 `mode = windowed_hdr`；
- 首轮关闭 OBS、ReShade、RTSS、Steam/NVIDIA Overlay 和其他 MOD；
- 保持 `start_online = false`，只做离线测试；
- 不要编辑、重命名或替换 `.sl2/.co2`，也不需要加载角色；
- 每次启动会截断日志，无需手动删除；必须在下一次启动前收集；
- 若原生全屏 HDR 在本次开机中出现游戏已知的偶发发灰，先重启并确认原生基线正常；
- 出现黑屏、持续闪烁、严重过曝或明显异常颜色时，关闭 HDR 并退出，不要反复切换。

## 第 1 组：无边框开启/关闭回归

一次启动内完成：

1. 以“无边框窗口化 + HDR 关闭”启动；
2. 打开 HDR 设置页，确认 HDR 可选择；
3. 开启 HDR，等待 10 秒，确认仍是 0.5.0 已验证的正常 HDR；
4. 关闭 HDR，等待 5 秒，确认恢复正常 SDR；
5. 退出并收集为 `v060-borderless-toggle-regression`。

预期日志包含：

```text
configuration: mode=windowed_hdr
HDR common-availability observer installed ... passthrough=true
EXPERIMENT: strict windowed HDR availability override enabled ...
HDR common availability ... native_eligible=false ... windowed_candidate=true, effective_eligible=true, mode=windowed_hdr
HDR menu gate ... upstream_eligible=true, original_grayed=false, effective_grayed=false, mode=windowed_hdr
managed SetColorSpace1 before Present ... transition=enable_hdr_pq ... success=true
managed SetColorSpace1 before Present ... transition=restore_previous ... success=true
```

候选检查日志可能由 `HDR common availability` 或 `HDR backend` 首先触发；两者都可以。
历史 0.6.0 日志中的同一菜单字段名为 `native_eligible`；0.6.1 改名是为了说明它已经包含
公共可用性 Hook 的上游结果，不是行为变化。

## 第 2 组：无边框 HDR 开启状态跨启动

### 第 2A 次启动：写入开启状态

1. 保持无边框，打开设置页并开启 HDR；
2. 确认画面为正常 HDR；
3. **不要关闭 HDR**，直接从游戏菜单正常退出；
4. 收集为 `v060-borderless-persist-on-write`。

### 第 2B 次启动：读取开启状态

1. 再次启动后先不要打开设置页，也不要加载角色，等待标题界面稳定 10 秒；
2. 打开 HDR 设置页，记录开关是否已经为“开启”且可选择；
3. 若已自动开启，确认画面/显示器状态为正常 HDR；
4. 将 HDR 关闭，等待 5 秒确认正常 SDR，再正常退出；
5. 收集为 `v060-borderless-persist-on-reload`。

成功的启动恢复应在用户打开设置页或手动切换前出现近似日志：

```text
HDR backend actual query ... live_config_hdr=unknown, backend_requested_hdr=true ... effective_actual=true, override=true, mode=windowed_hdr
HDR color-space synchronization request ... desired=HDR/PQ
managed SetColorSpace1 before Present ... transition=enable_hdr_pq ... success=true
```

同时，不应在用户操作前出现把 HDR 从 `1` 写回 `0` 的 `graphics-config apply`。如果启动仍为
关闭，请保留首次 `HDR common availability` 的时间、`active_swap_chain`、`revision`、候选结果
和全部 `SAFETY` 行；不要为了重试而修改存档。

## 第 3 组：无边框 HDR 关闭状态跨启动

第 2B 次启动退出时已经保存关闭状态。再启动一次：

1. 不打开设置页、不加载角色，等待 10 秒；
2. 确认没有自动进入 HDR/PQ；
3. 打开设置页，确认 HDR 为“关闭”且仍可选择；
4. 不改设置，正常退出；
5. 收集为 `v060-borderless-persist-off-reload`。

预期后端为 `backend_requested_hdr=false`、`effective_actual=false`，且用户操作前没有
`desired=HDR/PQ` 或 `transition=enable_hdr_pq`。

## 第 4 组：普通窗口化与持久化

前 3 组全部正常后再做本组。

### 第 4A 次启动：窗口化开启

1. 切换到普通“窗口化”，确认 HDR 初始为关闭；
2. 打开 HDR 设置页，确认选项可选择；
3. 开启 HDR，等待 10 秒并检查高光、暗部、黑位和色彩；
4. 保持 HDR 开启并正常退出；
5. 收集为 `v060-windowed-persist-on-write`。

### 第 4B 次启动：窗口化恢复

1. 再次启动后先等待 10 秒，不打开设置页、不加载角色；
2. 确认仍为普通窗口化；
3. 打开设置页，确认 HDR 自动恢复为开启且画面正常；
4. 关闭 HDR，确认恢复正常 SDR，再退出；
5. 收集为 `v060-windowed-persist-on-reload`。

窗口化成功日志的候选详情应为 `windowed=true`、`exclusive_fullscreen=false`、10 位、flip-model、
PQ 输出及 `PRESENT` 支持。窗口尺寸与无边框不同是正常现象；若格式、SwapEffect 或输出条件
不同，MOD 应拒绝启用并记录具体原因。

## 日志收集命令

每次游戏退出后、下次启动前运行：

```powershell
.\scripts\collect-logs.ps1 `
  -LogPath 'D:\你的Mod目录\natives\EldenRingWindowedHDR.log' `
  -Label 'v100-rc-borderless-default-toggle' `
  -GameExePath 'D:\你的Steam库\steamapps\common\ELDEN RING\Game\eldenring.exe'
```

每次替换 `-Label`。请填写生成目录中的 `observations.txt`，尤其记录：启动前预期保存状态、
打开设置页前后的状态、退出时状态、是否加载角色，以及视觉异常。原始日志可能包含本机路径，
不要提交到公开仓库。

`-GameExePath` 可以省略，但建议始终提供。省略时只会让 `system.txt` 缺少脚本追加的 EXE
元数据；DLL 日志仍会记录实际运行 EXE 的大小、SHA-256 和完整结构解析结果。当前收集脚本
会在 `system.txt` 中明确标记这一情况。

## 通过与停止条件

通过下限：

- 无边框开启/关闭仍分别是正常 HDR/SDR；
- HDR 开启和关闭都能跨启动准确恢复；
- 普通窗口化能通过相同候选检查，并得到正常 HDR/SDR；
- Windows DisplayConfig 报告活动 HDR 时，8 bpc 不再使选项灰显，并且只产生一次精度警告；
- 输出身份或 Advanced Color 状态变化后，500 ms 低频复核能使候选安全切换并在条件恢复后重试；
- 所有受管 `SetColorSpace1` 都成功，且没有 `SAFETY`、设备移除或崩溃；
- 启动恢复不要求打开设置页或加载角色。

出现以下任一情况就停止对应组并回传日志：

- 公共可用性 Hook、应当满足条件的候选检查或实际受管颜色空间调用失败；
- HDR 仍在启动时被改回关闭；
- 开启后发灰、过曝、黑位抬升、颜色异常、闪屏或黑屏；
- 关闭后未完整恢复 SDR；
- 普通窗口化交换链不满足候选条件。

0.6.0 已通过这些测试；维护者随后还通过了 Windows HDR 关闭回退和双 HDR 显示器移动/跨屏
的视觉测试。1.0.0 的双版本回归又通过了 Alt+Tab 以及与 UnlockTheFps 同时加载。但这些
结果只代表当前 NVIDIA/显示器环境和明确组合。1.0.1 已通过本机 8 bpc 及 HDR/SDR 跨屏，
但同屏 Windows HDR 热切换因陈旧 `GetDesc1` 失败；1.0.2 已在同一 NVIDIA／App Ver. 1.17
环境通过双向陈旧 DXGI 状态和 8 bpc 副屏 HDR 开启复测。首轮 AMD 日志已经排除一例 AMD API
故障，但没有完成视觉验收；休眠恢复、AMD/Intel 全面验证以及其他 Overlay/MOD 共存仍需
后续测试。
