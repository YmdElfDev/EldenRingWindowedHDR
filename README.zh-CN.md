# Elden Ring Native Windowed HDR

版本 1.0.4 · Luna (a492219408)

[English](README.md)

通过 ModEngine3，让《艾尔登法环》在“无边框窗口化”和普通“窗口化”下使用游戏原生 HDR 渲染。它不是 Auto HDR、ReShade 预设或 SDR 转 HDR 滤镜。HDR 开关和持久化设置仍由游戏管理，MOD 负责同步呈现时的 PQ／SDR 色彩空间。

[Nexus Mods](https://www.nexusmods.com/eldenring/mods/10772) · [GitHub Releases](https://github.com/YmdElfDev/EldenRingWindowedHDR/releases)

## 使用要求与安装

Windows x64 版 DLL 依赖 VCRUNTIME140.dll。系统缺少此文件时，安装 Microsoft Visual C++ v14 x64 可再发行组件。https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist/

- 支持 HDR 的显示器，并在 Windows 中为当前显示游戏的显示器开启“使用 HDR”。
- ModEngine3；仅限离线使用，不要在绕过反作弊后进入官方匹配。
- 兼容的游戏 EXE 和 10 位 flip-model 游戏交换链。活动线缆格式可以为 8 bpc，但会有输出精度警告；条件允许时优先使用 10 bpc。

完整解压发布包，用 ModEngine3 启动附带的 `EldenRingWindowedHDR.me3`。在游戏中选择无边框或窗口化，再到设置页开启 HDR。DLL 与 INI 保持同目录，默认配置为 `mode = windowed_hdr`。

合并到其他启动配置时，在本 MOD 的 DLL 项中同时保留两项加载设置：

```toml
[[natives]]
path = 'natives/EldenRingWindowedHDR.dll'
optional = false
enabled = true
load_early = true
initializer = { function = "elden_ring_windowed_hdr_init" }
```

详细玩家说明：[中文 TXT](packaging/release/README.zh-CN.txt)、[English TXT](packaging/release/README.txt)。

## 验证范围

App 1.17.1 和 1.17.2 的三处 HDR 代码特征离线各有唯一匹配。两个版本的完整运行时定位和实际 HDR 输出仍待实机验证。

App Ver. 1.16.2／文件版本 2.6.2.0 和 App Ver. 1.17／文件版本 2.7.0.0 已在维护者的 NVIDIA 环境通过窗口态 HDR、SDR 恢复和保存状态回归。未来游戏更新只有在签名唯一性、调用关系、虚表／RTTI 和内存检查全部通过后才尝试兼容；检查失败会保留原生行为并记录原因。

1.0.3 将被动 DXGI 观测提前到哈希与签名扫描之前。当前 NVIDIA／1.17 的三次回归通过，包括两个此前复现漏捕获问题的晚加载配置；共 14 次受管色彩空间提交成功。这三次均及时捕获创建过程，**没有触发已有交换链补捕获兜底**，该分支仍待实机验证。

当前环境也已确认 Windows HDR 热状态识别、普通窗口化缓冲重建及记录到的跨屏恢复。AMD／Intel、任意 Overlay 组合、显示器断连和休眠恢复不承诺普遍可用。MOD 不会让 SDR 显示器产生真正 HDR，不会修改 Windows HDR 设置，也不直接编辑游戏文件或存档。

## 反馈与日志

`natives/EldenRingWindowedHDR.log` 每次启动都会覆盖。反馈加载问题时，请提供对应 DLL 日志、实际使用的 .me3 配置及 ModEngine3 日志。“初始化成功”不等于已捕获交换链或 HDR 已生效。

```powershell
.\scripts\collect-logs.ps1 -LogPath '路径\EldenRingWindowedHDR.log' -Label '无边框-HDR测试' -ProfilePath '路径\启动配置.me3'
```

还可传入 `-GameExePath`、`-LoaderLogPath` 和 `-OutputRoot`。支持 PowerShell 7 和 Windows PowerShell 5.1 的中文标签。请先收集再修改启动配置；公开反馈前可脱敏用户名、路径等信息。

## 构建

公开库包含完整构建所需内容，不依赖私有文档、生成器或游戏样本。准备 Rust 的 `x86_64-pc-windows-msvc` 目标与 Visual C++ 构建工具，然后执行：

```powershell
.\scripts\build.ps1
.\scripts\package.ps1 -SkipBuild
```

构建脚本会运行格式检查、严格 Clippy、测试和 Release 构建；优先使用 mise 管理的 Cargo，否则使用 PATH 中的 Cargo。GitHub Actions 固定 Rust 1.100.1。

打包要求 Git 工作树干净，在 `dist/` 生成运行 ZIP、对应源码 ZIP 及各自 SHA-256。源码 ZIP 中也包含独立构建所需的全部公开文件。

## 许可

Copyright (C) 2026 Luna (a492219408)。

本项目采用 **GPL-3.0-only**，仅限 GPL 第 3 版，不是“第 3 版或更新版本”。完整条款见 [LICENSE](LICENSE)，项目声明见 [COPYRIGHT](COPYRIGHT)，改编的 MIT 部分保留其[第三方许可与署名](THIRD_PARTY_NOTICES.md)。分发二进制时应同时提供该版本的对应源码；打包脚本会一起生成源码包。
