# EldenRingBorderlessHDR 0.6.1 历史审计与 1.0.0 发布补充

## 2026-09-07：1.0.3 加载健壮性补充（提前观测已实机通过）

本次没有重做或覆盖下文历史验收。针对 1.0.2 已复现的漏捕获交换链问题，先提前被动导入
观测，再增加经游戏后端活体指针、COM、窗口归属和虚表验证的限次补捕获。未取消内部
结构解析、10 位 flip-model、Advanced Color HDR、PRESENT 支持或颜色空间所有权检查。
补捕获历史标签为 unknown；建立安全 SDR 基线前不得启用 HDR/PQ。正常创建捕获与晚捕获
共用安装锁，基线状态先于 Present Hook 发布，CAS 安装失败时移除本次临时状态。

本机 Cargo 1.96.0 检查：`cargo fmt --all -- --check`、严格 Clippy、58 项测试通过
（原有桌面 DisplayConfig 手动探针 1 项默认忽略）、Windows MSVC release 构建通过。
GitHub Actions 仍固定 Rust 1.98.0，本轮没有声称已运行远端 CI。
日志收集脚本使用明确标为 `synthetic` 的假日志验证带/不带配置附件的归档、哈希记录及
缺失参数提示；沙箱下 CIM 被拒绝，脚本正确记录失败，不把它写成已采集真实 GPU 信息。
这些归档不是游戏测试证据，不提交至 Git。

新增 COM 测试覆盖完整授权前不补捕获、QI 引用平衡、Present/SetColorSpace1/Release 转发、
未知基线拒绝、外部 SDR/PQ、失败锁存、并发 epoch、虚表变更拒绝和限次重试。
上述构建后，维护者执行了 [本轮三次启动](testing.zh-CN.md)，反馈视觉未发现问题。三份
运行日志、启动配置及 ME3 日志的归档哈希全部核对通过；ME3 实际加载参数确认第一组
early + initializer，后两组 late + 无 initializer。14 次受管颜色空间调用全部成功，未发现
兼容性失败、漏捕获、SAFETY、非零 HRESULT 或加载器错误。

后两组在 14/12 ms 捕获工厂、663/577 ms 捕获交换链，远早于 1666/1408 ms 初始化完成。
因此本机故障配置的成功来自提前观测，不是补捕获。启动恢复、普通窗口化缓冲重建、跨屏
与记录到的系统 HDR 变化均正常；第三组系统重开 HDR 前游戏开关曾被写为关闭，不夸大
该段为保持开关不变的自动恢复。三份 observations 仍为空模板，视觉判定引用维护者反馈。

当前发行目录与构建目录的 DLL 哈希一致，文件时间早于三次测试，SHA-256 为
`AAEB4201DA2FDD5CCEB3D2EA5EB7EC315F834F179C0268D66A42E5C4E2C6AB9D`。
本轮仅更新验证文档，未重编译或替换实测 DLL，也未覆盖发行目录中的运行日志。
本轮没有触发晚捕获；驱动上的未知基线恢复、issue 用户的实际环境及 AMD 新回归仍待证据，
不得将提前捕获的成功写成这些分支也已经通过。

> 本文前半部分保留 0.6.1 审计时的文件名、哈希和打包结论，作为历史证据；文末另列
> `Elden Ring Native Windowed HDR` 1.0.0 的发布层变更，二者不可混用。

审计日期：2026-08-31

目标游戏：App Ver. 1.17 / `eldenring.exe` 2.7.0.0

已实机验证实现：0.6.0 `windowed_hdr`

审计补丁版本：0.6.1

## 审计结论

在本项目定义的 0.6.0 验收范围内，没有发现阻止交付的问题。六次启动均通过目标 EXE 强
校验，所有必要 Hook 均安装成功；无边框和普通窗口化的严格候选条件成立，HDR/PQ 开启、
SDR 恢复以及游戏自身开关的开启/关闭持久化形成了完整闭环。维护者同时确认六次测试的
画面与操作结果均符合 `docs/testing.zh-CN.md` 的预期。

结论只适用于当前已测环境和固定 EXE 哈希。0.6.1 没有改变已验证的正常 HDR 状态机路径；
它只收紧失败路径、未知 Hook 冲突处理和发布脚本的数据保护。0.6.1 DLL 已完成本地静态检查
与构建，但没有再次启动真实游戏，因此运行时证据仍归属于 0.6.0。

## 测试证据完整性

收集脚本未传入 `-GameExePath`，所以六份 `system.txt` 没有由脚本追加的 EXE 路径、版本、
大小和哈希。这不影响本轮判定：DLL 在安装任何 Hook 前会自行读取实际运行中的主程序，
六份日志都记录了同一结果：

```text
target executable size: 87024720 bytes
target executable SHA-256: D1A84083C6C7C7902162FF098F7D86812839AA6B3575959398857E539C488134
configuration: mode=windowed_hdr
```

该值也与只读备份重新计算的大小、文件版本和 SHA-256 一致。六份 `observations.txt` 仍是
空模板，因此日志只能证明程序状态；视觉判断依据维护者在测试完成后给出的“所有测试均
符合预期”，不能从空模板独立重建显示器型号、连接方式、Overlay 或 Alt+Tab 结果。

## 六组 0.6.0 实机结果

测试系统日志记录为 Windows 11 build 26200、GeForce RTX 4090 D、驱动
`32.0.16.1074`。目标输出为 `\\.\DISPLAY2`，报告 10 bpc、PQ、亮度范围
`0.010..420.000 nits`；六次均无 `SAFETY`、失败 HRESULT、`success=false`、候选拒绝或
Hook 缺失。

| 日志 | 已确认的程序闭环 |
| --- | --- |
| `20260831-054033-v060-borderless-toggle-regression` | 无边框候选通过；实时 HDR `0→1→0`；PQ 开启和 `G22/P709` 恢复均成功。 |
| `20260831-054124-v060-borderless-persist-on-write` | 无边框开启 HDR 后以开启状态退出；PQ 提交成功。 |
| `20260831-054302-v060-borderless-persist-on-reload` | 打开设置页前，游戏后端已以 `live_config_hdr=unknown`、`backend_requested_hdr=true` 恢复 HDR；随后关闭并恢复 SDR。 |
| `20260831-054516-v060-borderless-persist-off-reload` | 保存关闭后重启未误启 PQ；菜单仍通过公共可用性覆盖保持可选择。 |
| `20260831-054654-v060-windowed-persist-on-write` | 切换到 `2560x1440` 普通窗口化后候选通过，HDR/PQ 开启成功并以开启状态退出。 |
| `20260831-054834-v060-windowed-persist-on-reload` | 普通窗口化在设置页打开前自动恢复 HDR/PQ；随后关闭并成功恢复 SDR。 |

持久化没有由 MOD 自建布尔值完成。日志证明窗口态公共可用性覆盖阻止了游戏把已保存的 HDR
请求归一化为关闭，实际序列化仍由游戏拥有；MOD 没有打开、解析或修改 `.sl2/.co2`。

## 实现与安全边界审计

- ModEngine3 配置保持 `start_online = false`、`load_early = true` 和显式 initializer；
  `DllMain` 只保存模块、关闭线程通知并启动工作线程。
- 初始化先校验文件名、`87,024,720` 字节和完整 SHA-256，再接触版本专用 RVA。
- 菜单 Hook 校验 RTTI、相邻虚表项和原函数体；三个 inline Hook 均校验完整入口字节，含
  RIP-relative security cookie 的公共可用性函数使用专用重定位 trampoline。
- DXGI 工厂和交换链使用对象级影子虚表，保留 `QueryInterface` / `Release` 生命周期、不同
  接口长度、内存区域边界和外部 Hook 链处理；相关压力测试来自并扩展了 `UnlockTheFps`。
- `windowed_hdr` 只在 10 位、至少双缓冲、flip-model、真实窗口态、PQ/10 bpc 输出及
  `CheckColorSpaceSupport(PRESENT)` 同时成立时改变内部资格结果。
- PQ 只在内部 HDR 请求获准后、对应帧 `Present` 前提交；关闭时在 SDR 帧前恢复此前记录的
  颜色空间。失败按交换链锁存，外部冲突会放弃所有权。
- 不修改真实 `GetFullscreenState`、Windows HDR、注册表、显示器模式、驱动配置、游戏 EXE
  或存档；目标版本不符或前提不成立时安全回退。

## 0.6.1 审计修正

- `CheckColorSpaceSupport` 观察 Hook 只在 HRESULT 成功时读取输出参数，避免失败调用留下的
  未初始化值被诊断代码读取。
- `windowed_hdr` 现在也被视为行为修改模式；若真正 HDR 菜单槽已被未知 Hook 修改，整个
  行为路径会拒绝叠加，而不是按只读观察规则继续。
- 菜单日志把公共可用性覆盖后的结果改称 `upstream_eligible`，避免误写成原生资格。
- 打包脚本若发现待替换目录含 `test-results` 会直接停止，防止重打同版本时删除实机证据。
- 日志收集脚本在未提供 `-GameExePath` 时会向 `system.txt` 写入明确说明。

## 已执行的本地检查

Cargo 不由本机 mise 管理，因此按项目规则直接使用 PATH 中的 Cargo 1.96.0：

```text
cargo fmt --all -- --check                                      通过
cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings
                                                                通过，0 warning
cargo test --locked --target x86_64-pc-windows-msvc             通过，41/41
cargo build --locked --release --target x86_64-pc-windows-msvc  通过
PowerShell AST 解析 build.ps1 / collect-logs.ps1 / package.ps1  通过
```

发布 DLL 为 COFF x86-64、64 位、`IMAGE_FILE_DLL`，保留 ASLR、High Entropy VA 和 NX；导出
`DllMain` 与 `elden_ring_borderless_hdr_init`。构建目录与打包目录中的 DLL SHA-256 均为：

```text
543753FE490FC57CF2F88C17E25079E575838B3DD36FF1D1A582C62982EDFA3A
```

ZIP 只含 `.me3`、DLL、INI、README、三份文档、许可证、第三方声明和日志收集脚本，没有
测试日志、游戏二进制、PDB、Ghidra 数据或存档。

## 仍未验证的范围

- AMD、Intel，以及其他 NVIDIA GPU、驱动、显示器和连接方式；
- HDR/SDR 混合显示器、Windows HDR 热切换、休眠/恢复和设备移除/重建；
- HDR 开启期间切换独占全屏、长时间运行和各种分辨率变化；
- ReShade、OBS、RTSS、Steam/NVIDIA Overlay、UnlockTheFps 及其他 DXGI MOD 共存；
- 游戏更新后的地址、字节、控制流和 ABI。

当前候选缓存以交换链对象和重配置 revision 为边界；只改变输出能力而没有触发交换链事件的
系统 HDR/显示器变化仍属于上述未验证范围。跨硬件和异常恢复矩阵完成前，本项目应描述为
“在固定 1.17 版本和当前 NVIDIA 环境已验证可用”，不能描述为通用 HDR MOD。

## 0.6.1 发布判定（历史）

0.6.1 可作为当前测试环境的受保护发布候选。发布 INI 继续默认 `observe`，避免在尚未覆盖的
硬件上自动改变行为；使用已验证功能时显式设置：

```ini
[HDR]
mode = windowed_hdr
```

真实游戏测试证据保留在本地 `EldenRingBorderlessHDR-0.6.0/test-results`，不纳入公开 ZIP。

## 1.0.0 首次发布准备补充（跨版本兼容层之前）

1.0.0 没有修改 `src/dxgi.rs`、`src/game_hdr.rs` 或 `src/windows.rs` 中已验证的 HDR/DXGI
状态机。发布层变更如下：

- 正式名称改为 `Elden Ring Native Windowed HDR`，避免 `Borderless` 让用户误以为普通
  “窗口化”不受支持；
- crate、DLL、INI、日志和 `.me3` 前缀统一为 `EldenRingWindowedHDR`；新的 ModEngine3
  initializer 为 `elden_ring_windowed_hdr_init`，同时保留旧 initializer 导出作为开发期配置
  兼容别名；
- 发布 INI 和缺省配置都改为 `mode = windowed_hdr`，因此首次运行缺少 INI 时也会创建并
  使用正式功能模式；`observe` 只保留为诊断选项；
- 玩家 ZIP 不再包含开发用 `docs` 与 `scripts`，只含 `.me3`、DLL、INI、双语 TXT README、
  `LICENSE.txt` 和 `THIRD_PARTY_NOTICES.txt`，并附独立 SHA-256 文件；
- 新增 GitHub Actions：普通 push/PR 构建并上传 ZIP artifact，`v<版本>` 标签在与
  `Cargo.toml` 版本完全一致时创建或更新 GitHub Release；
- MIT 主署名改为 `Luna (a492219408)`；第三方声明继续保留历史来源中的 `YmdElf` 与
  `Luca2040`。

维护者在 0.6.x 核心实现上追加确认了 Windows HDR 关闭时安全保持不可用，以及两台均开启
HDR 的显示器间跨屏显示和 `Win + Shift + Left/Right` 移动仍为正常 HDR；该轮没有新增 DLL
日志，属于操作与视觉证据。HDR/SDR 混合显示器、运行时热切换和断连仍未覆盖。

1.0.0 已完成的本地构建、静态检查、发布包清单与最终哈希记录在本节后续审计结果中：

```text
EldenRingWindowedHDR.dll SHA-256: CC550681B1D36221FE37183E5B0DABA21F5805F54A7A60B99123DABD788928BB
EldenRingWindowedHDR-1.0.0.zip SHA-256: A3FA5A664BEC28C38A325CB0E3083024618E2AF8D5643D4B3E3D7918BDACAD2B
```

Cargo 不由 mise 管理，本轮直接使用 PATH 中的 Cargo。`cargo fmt --all -- --check`、带
`-D warnings` 的 Clippy、41/41 单元测试和 x64 MSVC Release 构建均通过。DLL 为 COFF
x86-64，具备 ASLR、High Entropy VA、NX 与 CFG instrumentation，导出 `DllMain`、新
initializer 和旧兼容 initializer。构建目录与打包目录中的 DLL 哈希一致。三个 PowerShell
脚本均通过 AST 解析；ZIP 校验文件与复算值一致，归档恰含 7 个运行/用户文档文件，没有
`docs`、`scripts`、`test-results`、PDB、日志或转储。两个 GitHub Actions 工作流还通过了
官方 `actionlint` 1.7.12 的本地静态检查。

改名后的最终 DLL/INI/.me3 组合尚未由本环境启动真实游戏。发布标签前应按
`docs/testing.zh-CN.md` 的“1.0.0 发布候选快速复核”完成三次启动并保存日志；在此之前，
1.0.0 的结论是“静态与本地构建通过、核心状态机继承既有实测、最终发行物待实机复核”。

## 1.0.0 跨版本兼容层后审计

审计日期：2026-08-31

本节覆盖前一节之后新增的 `src/game_compat.rs` 及其接入改动，并取代前一节记录的 1.0.0
DLL/ZIP 哈希。HDR 候选判定、内部状态覆盖和 Present 前 PQ 状态机没有改变；改变的是四个
游戏内部 Hook 目标的取得、版本判断和失败回退方式。

### 双版本静态证据

重新计算备份目录后确认同版本“有 DLC/无 DLC”EXE 字节一致，得到两个唯一目标：

| App Ver. | 大小 | SHA-256 | 结果 |
| --- | ---: | --- | --- |
| 1.16.2 | 86,998,096 | `34102B1C08BB5F769A724427A6F70FE29B3B732C31CF73693F861C48D3492DDB` | 全部静态解析条件通过；本节后续实机验收通过 |
| 1.17 | 87,024,720 | `D1A84083C6C7C7902162FF098F7D86812839AA6B3575959398857E539C488134` | 全部静态解析条件通过；旧固定地址及本节后续动态解析实现均有实机证据 |

对两个真实磁盘 EXE 执行与运行时相同的签名和关系复核，均得到：公共可用性签名 1 个、直接
调用者 2 个、HDR 灰显谓词 1 个、RTTI/COL 虚表 1 个且有 4 个可执行 `lea` 引用、配置复制
函数 1 个、后端查询 1 个。动态 Cookie 和全部 RVA 与各版本的 Ghidra 结果一致。具体地址和
算法边界见 `docs/version-compatibility.zh-CN.md`。

运行时不再把未知完整哈希直接判死，也不会因哈希未知而使用旧地址。已知哈希必须同时通过
动态解析和预期 RVA 复核；未知哈希必须通过唯一机器码、多重调用关系、RTTI/COL、六项虚表、
关键字段、Cookie 目标与页边界的整组检查。失败时不安装任何游戏内部 HDR Hook、不请求
受管 PQ，只保留 DXGI/AGS 诊断并记录 `COMPATIBILITY FAILURE`。因此新版游戏仍可启动并
提供异常日志，但窗口态 HDR 保持游戏原生不可用状态。

### 本地检查与发布物

Cargo 不由本机 mise 管理，本轮按规则直接使用 PATH 中的 Cargo。以下检查全部通过：

```text
cargo fmt --all -- --check                                      通过
cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings
                                                                通过，0 warning
cargo test --locked --target x86_64-pc-windows-msvc             通过，43/43
cargo build --locked --release --target x86_64-pc-windows-msvc  通过
PowerShell AST 解析 build.ps1 / collect-logs.ps1 / package.ps1  通过
```

当前 Release DLL 为 COFF x86-64、64 位、`IMAGE_FILE_DLL`，保留 ASLR、High Entropy VA、
NX 与 CFG instrumentation；导出 `DllMain`、`elden_ring_windowed_hdr_init` 和旧兼容
initializer。构建目录与打包目录中的 DLL 哈希一致：

```text
EldenRingWindowedHDR.dll SHA-256: 34990F3C9FC48C6D08D4D65F5B15047DB8813F25C8641BEFBF1CA969E2C32148
EldenRingWindowedHDR-1.0.0.zip SHA-256: 9D2C1D6CFE051271D84C413B062EC6FF7677F2C4B8C2BDED92EE0DE344277409
```

ZIP 校验文件与复算值一致，归档仍恰含 7 个玩家文件：`.me3`、DLL、INI、双语 TXT README、
许可证和第三方声明；不含 `docs`、`scripts`、日志、测试结果、PDB、游戏二进制或 Ghidra
数据。Nexus Short description 为 253 字符，仍低于 350 字符限制。

### 实机回归前发布判定（历史）

静态实现、双版本解析、单元测试、Release 构建和玩家包审计均通过，没有发现可由本地检查
确认的阻止问题。但当前 DLL 的动态解析器尚未在真实 `eldenring.exe` 进程中运行；旧 1.17
实机证据只能证明 HDR 状态机，不能证明新 PE 内存扫描、动态地址传递和二次安装校验已经在
游戏内执行。因此正式发布前仍需按 `docs/testing.zh-CN.md` 的“1.0.0 跨版本解析器短回归”
在 1.17 完成两次启动，并保存含完整 `COMPATIBILITY` 闭环的日志。

当时 1.16.2 只能标记为“静态结构兼容，待实机验证”；未知哈希即使被自动接受，也只能标记
为“结构兼容但未验证”。在后续短回归完成前，该包只是可测试的发布候选。以下新一节记录
随后完成的真实游戏验收，并取代本段发布判定。

## 1.0.0 跨版本动态解析器实机验收

验收日期：2026-08-31

### 证据范围

维护者使用 `dist\EldenRingWindowedHDR-1.0.0` 中的正式 DLL、INI 与 `.me3`，以发布默认
`mode = windowed_hdr` 在两个已知版本各完成两次真实游戏启动：

| 日志目录 | 指纹 | 场景与日志结果 |
| --- | --- | --- |
| `20260831-184648-v100-compat-117-borderless-resolve` | 1.17 / `D1A840...8134` | 无边框 `HDR→SDR→HDR`；PQ 成功 2 次、SDR 恢复成功 1 次 |
| `20260831-184836-v100-compat-117-persist-windowed` | 1.17 / `D1A840...8134` | 打开设置页前自动恢复 HDR；普通窗口化 Resize 后重提交 PQ；SDR 恢复成功，随后额外重开 HDR 也成功 |
| `20260831-190000-v100-compat-116-borderless-resolve` | 1.16.2 / `34102B...2DDB` | 无边框 `HDR→SDR→HDR`；PQ 成功 2 次、SDR 恢复成功 1 次 |
| `20260831-190104-v100-compat-116-persist-windowed` | 1.16.2 / `34102B...2DDB` | 打开设置页前自动恢复 HDR；关闭后 SDR 恢复成功 |

四份 `system.txt` 都记录了实际启动 EXE 的完整路径、大小、文件版本和 SHA-256，与目标指纹
一致。测试环境为 Windows 11 build 26200、GeForce RTX 4090 D、驱动 `32.0.16.1074`、
ASUS PG32UCDP（HDMI 2.1）；交换链输出为 `\\.\DISPLAY2`、10 bpc、PQ，峰值亮度日志为
420 nits。

### 兼容层与状态机审计

每次启动均得到以下闭环：

- 已知版本识别正确，但仍执行完整动态扫描；
- 公共 HDR 可用性签名唯一、直接调用者恰为 2、菜单谓词候选唯一；
- RTTI/COL 虚表唯一且有 4 个可执行 `lea` 引用；
- 配置复制和后端查询签名各唯一，安全 Cookie 落在 `.data`；
- 整组 RVA 与对应已知版本配置完全一致；
- `hook summary` 的 `hdr_menu_gate`、`hdr_common_availability`、
  `graphics_config_apply`、`hdr_backend_actual_query`、`hdr_backend_experiment`、
  `hdr_color_space_sync` 与 `windowed_hdr` 全部为 `true`。

四份日志合计记录 8 次受管 `enable_hdr_pq` 和 4 次 `restore_previous`，全部返回
`HRESULT=0x00000000, success=true`。其中 1.17 持久化测试的三次 PQ 包含启动恢复、普通
窗口化 `ResizeBuffers` 后的新代次重提交，以及维护者最后额外重开 HDR；这不是无界逐帧
重试。日志没有 `COMPATIBILITY FAILURE`、安全回退、`SAFETY`、非零 HRESULT、设备移除、
颜色空间所有权冲突或崩溃。

维护者明确确认四次视觉观察全部正常。第一份 `observations.txt` 只填写了部分环境项，其余
文件仍保留模板；因此视觉结论来自维护者随日志提交的明确说明，而非日志自动判定。四次均
同时加载 UnlockTheFps，OBS 使用 P010/PQ 游戏源预览，Alt+Tab 未出现问题。该证据确认这个
明确组合可以工作，但不能推导为所有 Overlay、捕获软件或 MOD 组合都兼容。

### 最终发布判定

动态目标解析、已知版本交叉核对、内部 Hook 安装、启动持久化、无边框/普通窗口态切换和
Present 前 PQ/SDR 交接均已在 1.16.2 与 1.17 的当前 NVIDIA/HDR 环境通过。没有发现阻止
1.0.0 正式发布的问题，当前玩家包可以作为正式版本发布。

该结论仍不覆盖 AMD、Intel、HDR/SDR 混合显示器、显示器断连、Windows HDR 运行中热切换、
休眠恢复、HDR 开启期间切换独占全屏或其他广泛 Overlay/MOD 组合。未来未知哈希即使通过
严格结构解析，也必须继续标记为“结构兼容但未实机验证”，不能沿用 1.16.2/1.17 的验证状态。

本轮又重新执行格式检查、带 `-D warnings` 的 Clippy、43/43 单元测试、x64 MSVC Release
构建及三个 PowerShell 脚本的 AST 解析，全部通过。最终 DLL 为 COFF x86-64、64 位
`IMAGE_FILE_DLL`，保留 ASLR、High Entropy VA、NX 与 CFG instrumentation，并导出
`DllMain`、`elden_ring_windowed_hdr_init` 和旧兼容 initializer。构建目录与玩家包 DLL
哈希一致。

重建后的 ZIP 校验文件与复算值一致，归档恰含 7 个玩家文件：`.me3`、DLL、INI、双语 TXT
README、许可证和第三方声明；源码 `docs`、`scripts`、`test-results`、日志、PDB、游戏
二进制和 Ghidra 数据均未进入归档。全部打包源文件与归档前目录副本逐项同哈希，Nexus
Short description 实际为 253 字符，低于 350 字符限制。本轮最终发布物：

```text
EldenRingWindowedHDR.dll SHA-256: 34990F3C9FC48C6D08D4D65F5B15047DB8813F25C8641BEFBF1CA969E2C32148
EldenRingWindowedHDR-1.0.0.zip SHA-256: 9FD5665A37686A616805EDE6BED485ED21F9D96519F1E72DA3CF643D691A3091
```

## GitHub Actions Rust 1.98 兼容修正

修正日期：2026-08-31

提交 `9c31faf` 推送后的 CI 日志显示，GitHub runner 自动取得了 Rust/Clippy 1.98.0。Clippy
1.98 新增 `chunks_exact_to_as_chunks`，而 `scripts/build.ps1` 使用 `-D warnings`，导致
`src/sha256.rs` 中两个在 1.96 下通过的 `chunks_exact(_mut)` 循环被提升为错误。失败发生在
Clippy 阶段，尚未进入测试、Release 构建或打包；不是 GitHub 权限、ModEngine3 配置或
HDR 实现失败。

修正包含两部分：

- 以固定索引重写 SHA-256 的 8 个输出字和 16 个输入字装载，消除新 lint；字节序、轮函数、
  文件读取和摘要输出未改变；
- CI 与 Release 工作流从浮动 `dtolnay/rust-toolchain@stable` 改为明确的
  `dtolnay/rust-toolchain@1.98.0`，使同一提交的 lint 规则可复现。

本轮在本机 Rust 1.96.0 重新通过格式检查、Clippy `-D warnings`、43/43 单元测试和 x64
Release 构建；已安装的 Clippy 1.98 nightly 也通过相同 Clippy 命令与 43/43 单元测试，其中
SHA-256 已覆盖标准已知向量和跨分块一致性。没有修改 `dxgi.rs`、`game_hdr.rs`、
`game_compat.rs`、`windows.rs`、配置状态机或 Hook 字节；因此此前双版本 HDR 实机结论仍适用。
该机械修正后没有再次启动真实游戏，新的 DLL 哈希只对应重建产物，不能伪写成又做了一轮
实机测试。

重建后的当前发布物为：

```text
EldenRingWindowedHDR.dll SHA-256: 8CF58FD3A57CC89924EB4C044AA473B3A09A0D33B2D3B82BC6FD1B6314D1C023
EldenRingWindowedHDR-1.0.0.zip SHA-256: 1B820B9B3C13BDFA8BDC8E1AB7EE916D7DAAABB194A687E7865D482BFD46F489
```

## 1.0.1 的 8 bpc 输出兼容与活动输出复核（已完成两组）

审计日期：2026-09-03；实机复核：2026-09-04

一台 AMD 测试机的 1.0.0 日志形成了同机对照：Windows HDR/PQ 开启但活动输出为 8 bpc 时，
候选只因 MOD 自身的 `BitsPerColor >= 10` 条件失败；改为 10 bpc 后，公共可用性、菜单、
后端实际状态、PQ 提交和 SDR 恢复均成功。另一份日志确认非主 HDR 显示器同样可以通过。
这些证据把当前故障定位为显示输出模式兼容策略，而不是已知的 AMD Hook/API 故障，但没有
归档视觉结论，不能写成 AMD 全面验证。

1.0.1 包含以下行为变化：

- 游戏交换链仍必须是 `R10G10B10A2_UNORM`、至少双缓冲、窗口态 flip-model；活动输出仍
  必须连接到桌面、报告 HDR10/PQ，并且 `CheckColorSpaceSupport(PQ)` 必须含 `PRESENT`；
- `IDXGI_OUTPUT_DESC1.BitsPerColor` 不再参与放行判断。低于 10 bpc 时只写入一次
  `COMPATIBILITY` 精度/色带警告；SDR 输出即使报告 `PRESENT` 支持也仍因不是 PQ 而拒绝；
- Present 与已验证游戏后端共享 500 ms 输出查询限流，比较设备名、桌面范围、显示器句柄、
  色彩空间和位深。变化、查询失败与恢复都会推进活动交换链 revision，使纯窗口移动和
  Windows HDR/输出模式变化不再复用旧候选缓存；
- Present 前若资格临时消失，只取消尚未调用的 PQ 提交、安排恢复并使缓存失效；实际
  `SetColorSpace1` 失败和外部颜色空间所有权冲突仍会锁存，避免逐帧争夺或无界重试；
- `scripts/collect-logs.ps1` 的人工观察模板新增主/副屏、输出位深、窗口移动等待、Windows HDR
  热切换和明显色带字段。详细三组测试步骤见 `docs/testing.zh-CN.md`。

本轮未修改 `src/game_compat.rs` 的签名、地址解析、字段语义、trampoline 或 Hook 目标。
本地完成并通过：

```text
cargo fmt --all -- --check
cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings
cargo test --locked --target x86_64-pc-windows-msvc        45/45 passed
cargo build --locked --release --target x86_64-pc-windows-msvc
PowerShell scripts/*.ps1 AST parse                         passed
```

Cargo 不由当前 mise 配置管理，因此依照仓库规则使用 PATH 中的 Cargo。1.0.1 玩家包恰含 7 个
文件；包内 DLL 与 Release 构建 DLL 哈希一致，ZIP 校验文件与复算值一致：

```text
EldenRingWindowedHDR.dll SHA-256: BC14BE2A5C46FB39EAD523F75CE70FC8D5DE3E99E276403CD9F469FDB81D94F2
EldenRingWindowedHDR-1.0.1.zip SHA-256: E540EC78C2ECD288FEE4D08C46DFACE4E3E35641E8209045AFA5371F76018B00
```

维护者随后用真正的 1.0.1 DLL 完成两组实机测试：

- `20260904-033349-v101-8bpc-hdr-output-move` 的日志 SHA-256 为
  `03842844097ABBC650753CE6AD8AD9597FF04F1F89FFD9B1B00F9A6F22C12F47`。窗口进入
  `\\.\DISPLAY1` 后记录 8 bpc/PQ、`eligible=true` 和一次精度警告；游戏 HDR
  `开启→关闭→开启` 的两次 PQ 提交与一次 SDR 恢复全部成功。随后在两台 HDR 显示器间移动，
  每次输出身份变化均推进 revision，视觉全部正常；
- `20260904-033848-v101-mixed-output-hot-change` 的日志 SHA-256 为
  `D65378D8FEC7B4144A1E6B7C5DF827D3D70616C42A7AFA6E963DE9C775FFA10C`。窗口从 HDR
  显示器移到 SDR 显示器时得到 `PQ→G22/P709`、`eligible=true→false` 和成功 SDR 恢复；
  移回后得到相反转换与成功 PQ 重提交，视觉符合预期。

第二组也证明 1.0.1 的 `GetDesc1` 轮询不足以处理**同一显示器**上的 Windows HDR 开关：
关闭主显示器 HDR 后日志约 35 秒没有记录输出环境变化，62.739 秒的 `ResizeTarget` 仍得到旧
PQ，游戏继续输出 HDR 像素而 DWM 已转入 SDR，视觉过曝；在副显示器开启 HDR 时，旧 G22/P709
也可继续滞留，HDR 不会自动恢复。全部颜色空间 API 调用本身成功，因此根因是系统热状态来源
陈旧，而不是受管 `SetColorSpace1` 失败。

所以 1.0.1 的 8 bpc 和 HDR/SDR 跨屏目标已经完成，但版本不能作为 Windows HDR 热切换的最终
修复；该问题由 1.0.2 继续处理。AMD 第三组因测试者暂时无空未执行，不能据此宣布 AMD 全面
通过。

## 1.0.2 的 Windows HDR 热切换判定修复与实机验收

审计日期：2026-09-04

1.0.2 针对上述有效 1.0.1 日志中的唯一新增失败点修改活动输出状态来源。游戏版本解析、菜单
可用性 Hook、内部 HDR 状态模拟、颜色空间所有权和 PQ/SDR Present 时序均未改变：

- 保留 `IDXGISwapChain::GetContainingOutput` 与 `IDXGIOutput6::GetDesc1`，继续记录 GDI 设备名、
  桌面区域、显示器句柄、原始色彩空间、位深和亮度；原始色彩空间不再作为系统 HDR 热状态；
- 使用 `GetDisplayConfigBufferSizes` / `QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS)` 取得一致的
  活动拓扑，以 DXGI 的 GDI 设备名唯一匹配 DisplayConfig source，再查询对应 target；
- Windows 11 优先使用 `DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO_2`，只有系统明确返回
  `ERROR_INVALID_PARAMETER` 或 `ERROR_NOT_SUPPORTED` 时才退回 v1。v2 只有在 Advanced Color
  active、HDR supported 且 `activeColorMode=HDR` 同时成立时才放行；v1 还会拒绝
  `wideColorEnforced`，因此 SDR 与 WCG 均拒绝；
- 同一 GDI source 对应多个 clone target 且状态不一致、拓扑持续变化、查询失败或无法匹配时，
  都安全拒绝窗口态 HDR。不会根据陈旧 PQ 猜测继续启用；
- 500 ms 输出签名现在同时包含 DisplayConfig flags、active mode、编码和位深。同屏 Windows
  HDR 变化会推进交换链 revision，让既有状态机恢复此前颜色空间或在条件恢复后重提交 PQ；
- 仍硬性要求游戏交换链为 `R10G10B10A2_UNORM`、至少双缓冲、窗口态 flip-model、输出连接
  桌面且 `CheckColorSpaceSupport(PQ)` 含 `PRESENT`。输出线缆低于 10 bpc 仍只产生去重质量
  警告，不会放宽游戏交换链格式。

本地完整检查结果：

```text
cargo fmt --all -- --check
cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings
cargo test --locked --target x86_64-pc-windows-msvc        49 passed; 1 ignored
cargo build --locked --release --target x86_64-pc-windows-msvc
PowerShell scripts/*.ps1 AST parse                         passed
```

被默认忽略的真实桌面探针另行执行并通过。当前机器返回：

```text
\\.\DISPLAY1: AdvancedColor v2, flags=0x000000D7, RGB, 8 bpc, active_mode=WCG, hdr_active=false
\\.\DISPLAY2: AdvancedColor v2, flags=0x000000F3, RGB, 10 bpc, active_mode=HDR, hdr_active=true
\\.\DISPLAY1: v1 comparison, flags=0x00000007, 8 bpc, WCG_enforced=true, hdr_active=false
\\.\DISPLAY2: v1 comparison, flags=0x00000003, 10 bpc, WCG_enforced=false, hdr_active=true
```

这同时验证了 ABI 布局、GDI source 到 DisplayConfig target 的映射，以及“WCG/自动颜色管理不
等于使用 HDR”的判断。候选单元测试还覆盖“陈旧 DXGI SDR + 当前 DisplayConfig HDR 应放行”
和“陈旧 DXGI PQ + 当前 DisplayConfig SDR 应拒绝”。

维护者随后完成 `20260904-131037-v102-windows-hdr-hot-change` 真实游戏测试。归档日志
SHA-256 为 `BC8845FE8F421B2EB086F2B13EA5E957D5D730A450204AA6D6676973A3A79B41`；收集器
记录实际加载的 1.0.2 DLL，目标游戏为 App Ver. 1.17／文件版本 2.7.0.0，大小
`87,024,720` 字节，EXE SHA-256 为
`D1A84083C6C7C7902162FF098F7D86812839AA6B3575959398857E539C488134`。运行时解析的全部
已知 RVA、交叉验证和 Hook 均通过。

该日志直接覆盖了单元测试中的两个相反陈旧状态：

- `DISPLAY2` 原地关闭 Windows HDR 时，`GetDesc1` 仍报告 PQ/10 bpc，但 Advanced Color 从
  `HDR` 变为 `WCG`；revision 推进、候选变为 false，并在下一次 SDR 帧前成功恢复 G22/P709；
- 同屏重新开启 Windows HDR 时，Advanced Color 恢复 `HDR`，候选重新成立并成功提交 PQ；
- 窗口移动到 `DISPLAY1` 后先因该屏为 WCG/SDR 正确恢复 SDR；随后为这个 8 bpc 输出开启
  Windows HDR 时，`GetDesc1` 仍报告旧 G22/P709，但 Advanced Color 变为 `HDR`，候选放行、
  预期的 8 bpc 质量警告只记录一次，PQ 提交成功。

日志共记录三次成功 `enable_hdr_pq` 和两次成功 `restore_previous`；这些受管调用的 HRESULT
全部为零，且没有兼容失败、`SAFETY`、设备移除或颜色空间所有权冲突。维护者在本轮明确反馈
“测试完了，未发现问题”。归档中的 `observations.txt` 仍为空模板，因此视觉结论来自这次
直接反馈，而不是对模板内容的推断。

Release DLL 为 COFF x86-64、64 位 DLL，保留 ASLR、High Entropy VA、NX 和 CFG
instrumentation，并导出 `DllMain`、`elden_ring_windowed_hdr_init` 与旧兼容 initializer。
玩家包恰含 7 个文件，包内 DLL 与 Release 构建 DLL 哈希一致，ZIP 校验文件与复算值一致：

```text
EldenRingWindowedHDR.dll SHA-256: 86D837469BCFA88F132AC22CB84BB208A3BE8FAB5451448CAD86183D9D0DA756
EldenRingWindowedHDR-1.0.2.zip SHA-256: C20CA8A9A08AB2BD1E85E2428EC5041EC7F6200960D75E00DBC5F439AAF7FDCE
```

当前判定是“源码、ABI、本机系统状态探针、发布包和当前 NVIDIA／App Ver. 1.17 游戏内
Windows HDR 热切换均通过”。1.0.2 已解决这台机器上由陈旧 `GetDesc1` 导致的同屏关闭过曝和
重新开启不恢复，也覆盖了副屏原始 DXGI 仍为 SDR 时的 HDR 启用；可以在这个明确验收范围内
发布。该结论不等于所有显示器热切换或跨硬件通用验证：AMD 第三组、Intel、显示器断连、
休眠恢复、HDR 期间切换独占全屏以及更广泛 Overlay/MOD 组合仍未完成。
