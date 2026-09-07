[CmdletBinding()]
param(
    [Parameter(Mandatory)]
    [string] $LogPath,

    [Parameter(Mandatory)]
    [string] $Label,

    [string] $GameExePath,

    [string] $ProfilePath,

    [string] $LoaderLogPath,

    [string] $OutputRoot
)

# 保存此脚本时使用 UTF-8 with BOM，以兼容 Windows PowerShell 5.1 和 PowerShell 7。
$ErrorActionPreference = 'Stop'
$RepositoryRoot = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$ResolvedLogPath = (Resolve-Path -LiteralPath $LogPath).Path
# Resolve optional evidence before creating an archive. Never infer which
# profile or loader log was used from unrelated files in a MOD directory.
$ExtraEvidence = @()
foreach ($Entry in @(
    @{ Source = $ProfilePath; Name = 'launch-profile.me3'; Kind = 'ME3 profile' },
    @{ Source = $LoaderLogPath; Name = 'modengine3.log'; Kind = 'ME3 loader log' }
)) {
    if (-not [string]::IsNullOrWhiteSpace($Entry.Source)) {
        $Item = Get-Item -LiteralPath (Resolve-Path -LiteralPath $Entry.Source).Path
        if ($Item.PSIsContainer) {
            throw "Expected an evidence file, not a directory: $($Item.FullName)"
        }
        $ExtraEvidence += @{
            Item = $Item; Name = $Entry.Name; Kind = $Entry.Kind
            Hash = (Get-FileHash -LiteralPath $Item.FullName -Algorithm SHA256).Hash
        }
    }
}
if (-not [string]::IsNullOrWhiteSpace($GameExePath)) {
    $GameExePath = (Resolve-Path -LiteralPath $GameExePath).Path
}
$ProjectVersion = (Select-String -LiteralPath (Join-Path $RepositoryRoot 'Cargo.toml') -Encoding UTF8 -Pattern '^version\s*=\s*"([^"]+)"$').Matches.Groups[1].Value
if ([string]::IsNullOrWhiteSpace($ProjectVersion)) {
    throw 'Cannot read package version from Cargo.toml'
}

# 按 UTF-8 读取 MOD 日志，避免 Windows PowerShell 5.1 将无 BOM 的 UTF-8 当作 ANSI。
$FirstLogLine = Get-Content -LiteralPath $ResolvedLogPath -TotalCount 1 -Encoding UTF8
if ($FirstLogLine -notmatch '^\[\s*\d+ ms\]\s+EldenRingWindowedHDR\s+([^\s]+)\s+starting from\s+(.+)$') {
    throw "The selected file does not begin with a recognizable EldenRingWindowedHDR startup line: $ResolvedLogPath"
}
$LoggedModVersion = $Matches[1]
$LoggedDllPath = $Matches[2].Trim()
if ($LoggedModVersion -ne $ProjectVersion) {
    throw "The selected log reports EldenRingWindowedHDR $LoggedModVersion, but this repository expects $ProjectVersion. The game likely loaded an old DLL or -LogPath points to a stale MOD directory."
}

$ResolvedLogItem = Get-Item -LiteralPath $ResolvedLogPath
$LogHash = (Get-FileHash -LiteralPath $ResolvedLogPath -Algorithm SHA256).Hash

# 保留中文等 Unicode 字符，只替换 Windows 文件名禁用字符和 ASCII 控制字符。
$SafeLabel = $Label.Trim() -replace '[<>:"/\\|?*\x00-\x1F]', '_'
# Windows 常规文件/目录名称不能以空格或句点结尾。
$SafeLabel = $SafeLabel -replace '[. ]+$', ''
if ([string]::IsNullOrWhiteSpace($SafeLabel)) {
    throw 'Label must not be empty after filename sanitization'
}

$Timestamp = Get-Date -Format 'yyyyMMdd-HHmmss'
if ([string]::IsNullOrWhiteSpace($OutputRoot)) {
    $OutputRoot = Join-Path $RepositoryRoot 'test-results'
}
$ResultRoot = Join-Path ([System.IO.Path]::GetFullPath($OutputRoot)) "$Timestamp-$SafeLabel"
$null = New-Item -ItemType Directory -Force -Path $ResultRoot

Copy-Item -LiteralPath $ResolvedLogPath -Destination (Join-Path $ResultRoot 'EldenRingWindowedHDR.log')
$IniPath = [System.IO.Path]::ChangeExtension($ResolvedLogPath, '.ini')
if (Test-Path -LiteralPath $IniPath) {
    Copy-Item -LiteralPath $IniPath -Destination (Join-Path $ResultRoot 'EldenRingWindowedHDR.ini')
}

$SystemLines = [System.Collections.Generic.List[string]]::new()
$SystemLines.Add("Collected: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss zzz')")
$SystemLines.Add("Label: $Label")
$SystemLines.Add("Source log: $ResolvedLogPath")
$SystemLines.Add("Source log last write: $($ResolvedLogItem.LastWriteTime.ToString('yyyy-MM-dd HH:mm:ss.fff zzz'))")
$SystemLines.Add("Source log SHA-256: $LogHash")
$SystemLines.Add("MOD version from log: $LoggedModVersion")
$SystemLines.Add("Loaded DLL from log: $LoggedDllPath")
$SystemLines.Add("Computer: $env:COMPUTERNAME")
$SystemLines.Add("OS: $([System.Environment]::OSVersion.VersionString)")
$SystemLines.Add("PowerShell: $($PSVersionTable.PSVersion)")
foreach ($Entry in $ExtraEvidence) {
    $Destination = Join-Path $ResultRoot $Entry.Name
    Copy-Item -LiteralPath $Entry.Item.FullName -Destination $Destination
    if ((Get-FileHash -LiteralPath $Destination -Algorithm SHA256).Hash -ne $Entry.Hash) {
        throw "Evidence changed during collection; archive is incomplete: $($Entry.Item.FullName)"
    }
    $SystemLines.Add("$($Entry.Kind) source: $($Entry.Item.FullName)")
    $SystemLines.Add("$($Entry.Kind) last write: $($Entry.Item.LastWriteTime.ToString('yyyy-MM-dd HH:mm:ss.fff zzz'))")
    $SystemLines.Add("$($Entry.Kind) SHA-256: $($Entry.Hash)")
}
if ([string]::IsNullOrWhiteSpace($ProfilePath)) {
    $SystemLines.Add('ME3 profile: -ProfilePath not supplied; load order and initializer settings cannot be inferred from this archive')
    Write-Warning 'For loading-timing tests, supply -ProfilePath and collect before editing that profile again.'
}
if ([string]::IsNullOrWhiteSpace($LoaderLogPath)) {
    $SystemLines.Add('ME3 loader log: -LoaderLogPath not supplied')
}

try {
    $OperatingSystem = Get-CimInstance Win32_OperatingSystem
    $SystemLines.Add("Windows caption: $($OperatingSystem.Caption)")
    $SystemLines.Add("Windows build: $($OperatingSystem.Version) build $($OperatingSystem.BuildNumber)")
}
catch {
    $SystemLines.Add("Windows CIM query failed: $($_.Exception.Message)")
}

try {
    foreach ($Gpu in Get-CimInstance Win32_VideoController) {
        $SystemLines.Add("GPU: $($Gpu.Name)")
        $SystemLines.Add("GPU driver: $($Gpu.DriverVersion)")
        $SystemLines.Add("GPU mode: $($Gpu.CurrentHorizontalResolution)x$($Gpu.CurrentVerticalResolution)@$($Gpu.CurrentRefreshRate) Hz, $($Gpu.CurrentBitsPerPixel) bpp")
    }
}
catch {
    $SystemLines.Add("GPU CIM query failed: $($_.Exception.Message)")
}

if (-not [string]::IsNullOrWhiteSpace($GameExePath)) {
    $ResolvedGameExe = (Resolve-Path -LiteralPath $GameExePath).Path
    $GameFile = Get-Item -LiteralPath $ResolvedGameExe
    $SystemLines.Add("Game EXE: $ResolvedGameExe")
    $SystemLines.Add("Game EXE size: $($GameFile.Length)")
    $SystemLines.Add("Game EXE version: $($GameFile.VersionInfo.FileVersion)")
    $SystemLines.Add("Game EXE SHA-256: $((Get-FileHash -LiteralPath $ResolvedGameExe -Algorithm SHA256).Hash)")
}
else {
    $SystemLines.Add('Game EXE: -GameExePath was not supplied; use the runtime size and SHA-256 recorded in EldenRingWindowedHDR.log')
}

$SystemLines | Set-Content -LiteralPath (Join-Path $ResultRoot 'system.txt') -Encoding utf8
@"
显示器型号：
连接方式（HDMI/DP）：
显示器排列与主/副显示器：
显卡控制面板报告的输出色深：
Windows“使用 HDR”状态：
游戏显示模式：
启动前预期保存的 HDR 状态：
进入设置页前观察到的 HDR/SDR 状态：
打开设置页后显示的 HDR 开关状态：
退出时的 HDR 开关状态：
HDR 选项是否灰显/可选择：
本次启动内执行的显示模式/HDR 切换：
本次窗口跨显示器移动与等待时间：
本次 Windows HDR 热切换：
本次是否加载角色存档：
测试场景与持续时间：
Alt+Tab 结果：
是否出现灰雾、过曝、黑位抬升、颜色异常、明显色带、闪屏或黑屏：
OBS 是否关闭；若开启，请记录视频格式、色彩空间和游戏是否最小化：
同时加载的 MOD / Overlay：
启动配置中的位置、load_early 和 initializer（附带配置仅反映收集时状态）：
本次配置是否在退出游戏后、收集日志前被修改：
其他备注：
"@ | Set-Content -LiteralPath (Join-Path $ResultRoot 'observations.txt') -Encoding utf8

Write-Host "Collected test evidence: $ResultRoot"
