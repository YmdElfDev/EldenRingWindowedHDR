Elden Ring Native Windowed HDR 1.0.4
=====================================

本 MOD 的作用
-------------

本 MOD 允许《艾尔登法环》在“无边框窗口化”和普通“窗口化”模式下使用游戏自身的
HDR 渲染链。它不是 ReShade 预设、后处理滤镜或 Auto HDR，而是让游戏原生的 HDR
渲染与窗口态交换链正确配合。

游戏内的 HDR 开关可以正常开启和关闭，状态仍由游戏自身保存。关闭 HDR 后，MOD 会恢复
正常 SDR 输出。

使用要求
--------

Windows x64 版 DLL 依赖 VCRUNTIME140.dll。系统缺少此文件时，安装 Microsoft Visual C++ v14 x64 可再发行组件。https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist/

App 1.17.1 和 1.17.2 的三处 HDR 代码特征离线各有唯一匹配。两个版本的完整运行时定位和实际 HDR 输出仍待实机验证。

- 《艾尔登法环》；App Ver. 1.16.2 / eldenring.exe 2.6.2.0 与 App Ver. 1.17 /
  eldenring.exe 2.7.0.0 均已完成实机验证；
- 支持 HDR 的显示器；
- 已在 Windows 中为当前显示游戏画面的显示器开启 HDR；
- ModEngine3；
- 关闭 Easy Anti-Cheat，仅限离线游玩。

已完成静态审计与实机验证的版本：

- App Ver. 1.16.2 / eldenring.exe 2.6.2.0；
  大小 86,998,096 字节；
  SHA-256 34102B1C08BB5F769A724427A6F70FE29B3B732C31CF73693F861C48D3492DDB。
- App Ver. 1.17 / eldenring.exe 2.7.0.0；
  大小 87,024,720 字节；
  SHA-256 D1A84083C6C7C7902162FF098F7D86812839AA6B3575959398857E539C488134。

以上两个版本均在当前 NVIDIA 测试机上通过同一运行时目标解析器与窗口态 HDR 回归。
未来游戏版本若相关代码结构没有变化，DLL 会在严格检查通过后尝试继续工作；检查存在任何
歧义时会安全保留游戏原生行为，并在日志中说明原因，而不是强行使用旧版本地址。

安装和使用
----------

1. 完整解压发布包，不要改变 .me3 文件与 natives 文件夹的相对位置。
2. 使用 ModEngine3 加载 EldenRingWindowedHDR.me3，并通过 ModEngine3 启动游戏。
3. 在 Windows 设置中，为支持 HDR 的显示器开启 HDR。
4. 在游戏中选择“无边框窗口化”或普通“窗口化”。
5. 打开游戏的 HDR 设置页，开启“高动态范围成像”。

如果合并到其他 .me3 配置，请在该 DLL 的 native 配置项中同时保留以下两项，并确保
DLL 路径指向本次版本：

    load_early = true
    initializer = { function = "elden_ring_windowed_hdr_init" }

1.0.3 新增了带安全检查的晚加载恢复，但它不能替代以上推荐加载设置。“初始化成功”
也不代表已捕获游戏交换链；可查看日志中的 LOADING / LATE CAPTURE 行。
本次新增恢复路径仍待真实游戏回归。

发布包附带的 INI 已使用正常功能模式：

    [HDR]
    mode = windowed_hdr

如果 Windows HDR 没有开启，或者当前显示器/交换链不满足所需条件，游戏内 HDR 选项会
保持不可选择。这是预期的安全行为。MOD 不会、也不可能让 SDR 显示器凭空产生真正 HDR
效果。

游戏交换链仍使用 10 位 HDR10 格式。如果 Windows 将当前 HDR 显示输出报告为 8 bpc，
1.0.2 仍会在其他 HDR 条件全部满足时允许使用，并在日志中写入 COMPATIBILITY 警告。
这种模式不等于错误的 SDR/HDR 色彩空间组合，但最终输出精度较低，渐变色带可能更明显；
显示器和连接方式允许时，仍推荐在显卡设置中选择 10 bpc。

卸载
----

在 ModEngine3 中停止使用 EldenRingWindowedHDR.me3，或删除解压后的 MOD 文件夹即可。
本 MOD 不修改 eldenring.exe、Windows HDR、显卡驱动设置、注册表或游戏存档。

问题排查
--------

- 确认显示游戏画面的显示器已在 Windows 中开启 HDR；
- v2 日志中的 AdvancedColor active_mode=2 [HDR], hdr_active=true 才表示当前输出真正使用
  Windows HDR；active_mode=1 [WCG] 只是广色域/自动颜色管理，不等同于“使用 HDR”。旧版
  v1 回退同样要求 hdr_active=true，并会拒绝 WCG_enforced=true；
- 检查日志中的 COMPATIBILITY 行；若出现 COMPATIBILITY FAILURE，说明当前游戏版本或其他
  MOD 改动了关键代码，本 MOD 不会启用窗口态 HDR；
- 单独的“COMPATIBILITY WARNING: allowing windowed HDR ... 8 bpc”是输出精度提示，不是
  兼容性失败；
- 保持 EldenRingWindowedHDR.dll 与 EldenRingWindowedHDR.ini 同在 natives 文件夹中；
- 如果同时使用会修改 DXGI 色彩空间或全屏状态的 MOD，可先暂时停用它们；
- 反馈问题时请附上 natives/EldenRingWindowedHDR.log。该日志每次启动都会被覆盖，请在
  再次启动游戏前保存。

兼容性说明
----------

当前 NVIDIA 测试环境已在以上两个游戏版本确认 HDR/SDR 开关、状态跨启动恢复和普通
窗口化；最终跨版本回归还通过了 Alt+Tab 以及与 UnlockTheFps 同时加载。Windows HDR 启动
关闭回退、两台 HDR 显示器移动、8 bpc HDR/SDR 开关以及 HDR/SDR 显示器间移动也已通过。
1.0.1 同时发现同一显示器运行中切换 Windows HDR 时，旧 DXGI 状态可能滞留；1.0.2 已改用
Windows DisplayConfig 当前活动模式，并在当前 NVIDIA／1.17 实机通过 Windows HDR 开关的
双向陈旧 DXGI 状态以及 8 bpc 副屏开启 HDR 回归。AMD、Intel、其他驱动/显示器、休眠恢复
以及更多 Overlay/MOD 组合仍未完成全面视觉验证。一台 AMD 电脑的诊断
日志已确认其 1.0.0 灰显来自旧版 10 bpc 输出门槛，而不是已知的 AMD API 失败；这仍不能
代表所有 AMD 硬件。

日志标记为“unknown executable accepted”的未来版本，在完成静态复核和对应实机回归前
只能视为实验性结构兼容。

本 MOD 仅用于 ModEngine3 离线运行。请勿在绕过反作弊后进入官方匹配。

许可证
------

Copyright (C) 2026 Luna (a492219408)。
本项目以 GPL-3.0-only 开源，仅限 GPL 第 3 版，不是“第 3 版或更新版本”。
详见 LICENSE.txt、COPYRIGHT.txt 与 THIRD_PARTY_NOTICES.txt；第三方 MIT 部分保留原条款。
本版本对应源码：
https://github.com/YmdElfDev/EldenRingWindowedHDR/releases
与运行包一同提供的 -source.zip 为对应源码包。
