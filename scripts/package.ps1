[CmdletBinding()]
param(
    [switch] $SkipBuild
)

$ErrorActionPreference = 'Stop'
$RepositoryRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$Version = (Select-String -Path (Join-Path $RepositoryRoot 'Cargo.toml') -Pattern '^version\s*=\s*"([^"]+)"$').Matches.Groups[1].Value
if ([string]::IsNullOrWhiteSpace($Version)) {
    throw 'Cannot read package version from Cargo.toml'
}

# The source archive must describe exactly the committed source being packaged.
$TrackedPaths = @(& git -C $RepositoryRoot ls-files)
if ($LASTEXITCODE -ne 0) { throw 'Packaging requires a Git source checkout' }
$Forbidden = @($TrackedPaths | Where-Object {
    $_ -match '(^|/)AGENTS\.md$|^(\.private|private|analysis|\.analysis|test-results)/|^packaging/nexusmods/'
})
if ($Forbidden.Count -ne 0) { throw "Private files are tracked: $($Forbidden -join ', ')" }
$Pending = @(& git -C $RepositoryRoot status --porcelain --untracked-files=normal)
if ($LASTEXITCODE -ne 0 -or $Pending.Count -ne 0) {
    throw 'Commit source changes before packaging so the source ZIP matches the build'
}

if ($SkipBuild) {
    Push-Location $RepositoryRoot
    try {
        cargo build --locked --release --target x86_64-pc-windows-msvc
        if ($LASTEXITCODE) { throw 'Incremental release build failed' }
    } finally { Pop-Location }
} else {
    & (Join-Path $PSScriptRoot 'build.ps1')
    if ($LASTEXITCODE -ne 0) {
        throw "build.ps1 failed with exit code $LASTEXITCODE"
    }
}

$DistributionRoot = [System.IO.Path]::GetFullPath((Join-Path $RepositoryRoot 'dist'))
$PackageRoot = [System.IO.Path]::GetFullPath((Join-Path $DistributionRoot 'EldenRingWindowedHDR'))
if (-not $PackageRoot.StartsWith($DistributionRoot + [System.IO.Path]::DirectorySeparatorChar, [System.StringComparison]::OrdinalIgnoreCase)) {
    throw "Refusing to package outside $DistributionRoot"
}

$ArchivePath = Join-Path $DistributionRoot "EldenRingWindowedHDR-v$Version-win64.zip"
$SourceArchivePath = Join-Path $DistributionRoot "EldenRingWindowedHDR-v$Version-source.zip"
foreach ($path in @($PackageRoot, $ArchivePath, "$ArchivePath.sha256", $SourceArchivePath, "$SourceArchivePath.sha256")) {
    if (Test-Path -LiteralPath $path) { throw "Release output already exists. Use a fresh checkout or output location: $path" }
}
$ReleaseDirectory = Join-Path $RepositoryRoot 'target/x86_64-pc-windows-msvc/release'
$Natives = New-Item -ItemType Directory -Path (Join-Path $PackageRoot 'natives') -Force
$Docs = New-Item -ItemType Directory -Path (Join-Path $PackageRoot 'docs') -Force
$Licenses = New-Item -ItemType Directory -Path (Join-Path $PackageRoot 'licenses') -Force
$Mit = New-Item -ItemType Directory -Path (Join-Path $Licenses.FullName 'LICENSES') -Force
Copy-Item -LiteralPath (Join-Path $ReleaseDirectory 'EldenRingWindowedHDR.dll') -Destination $Natives.FullName
Copy-Item -LiteralPath (Join-Path $RepositoryRoot 'packaging/EldenRingWindowedHDR.me3') -Destination $PackageRoot
Copy-Item -LiteralPath (Join-Path $RepositoryRoot 'packaging/release/QUICKSTART.txt') -Destination (Join-Path $PackageRoot 'README.txt')
Copy-Item -LiteralPath (Join-Path $RepositoryRoot 'EldenRingWindowedHDR.ini') -Destination $Natives.FullName
Copy-Item -LiteralPath (Join-Path $RepositoryRoot 'packaging/release/README.txt') -Destination $Docs.FullName
Copy-Item -LiteralPath (Join-Path $RepositoryRoot 'packaging/release/README.zh-CN.txt') -Destination $Docs.FullName
Copy-Item -LiteralPath (Join-Path $RepositoryRoot 'RELEASE_NOTES.md') -Destination $Docs.FullName
Copy-Item -LiteralPath (Join-Path $RepositoryRoot 'LICENSE') -Destination $Licenses.FullName
Copy-Item -LiteralPath (Join-Path $RepositoryRoot 'COPYRIGHT') -Destination $Licenses.FullName
Copy-Item -LiteralPath (Join-Path $RepositoryRoot 'third_party/Rust-COPYRIGHT-library.html') -Destination $Licenses.FullName
Copy-Item -LiteralPath (Join-Path $RepositoryRoot 'THIRD_PARTY_NOTICES.md') -Destination $Licenses.FullName
Copy-Item -LiteralPath (Join-Path $RepositoryRoot 'LICENSES/UnlockTheFps-MIT.txt') -Destination $Mit.FullName
Copy-Item -LiteralPath (Join-Path $RepositoryRoot 'packaging/release/THIRD_PARTY_NOTICES.txt') -Destination $Licenses.FullName
& (Join-Path $PSScriptRoot 'write-build-info.ps1') -Dll (Join-Path $Natives.FullName 'EldenRingWindowedHDR.dll') -Version $Version -SourceArchive "EldenRingWindowedHDR-v$Version-source.zip" -Destination (Join-Path $Docs.FullName 'BUILD_INFO.json')

Compress-Archive -LiteralPath $PackageRoot -DestinationPath $ArchivePath -CompressionLevel Optimal
$ArchiveHashPath = "$ArchivePath.sha256"
$ArchiveHash = (Get-FileHash -LiteralPath $ArchivePath -Algorithm SHA256).Hash.ToLowerInvariant()
"$ArchiveHash  $([System.IO.Path]::GetFileName($ArchivePath))" | Set-Content -LiteralPath $ArchiveHashPath -Encoding ascii

Write-Host "Package directory: $PackageRoot"
Write-Host "Package archive:   $ArchivePath"
Write-Host "SHA-256 file:      $ArchiveHashPath"

& git -C $RepositoryRoot archive --format=zip "--prefix=EldenRingWindowedHDR-v$Version-source/" "--output=$SourceArchivePath" HEAD
if ($LASTEXITCODE -ne 0) { throw 'Cannot export the corresponding source archive' }
$SourceHash = (Get-FileHash -LiteralPath $SourceArchivePath -Algorithm SHA256).Hash.ToLowerInvariant()
"$SourceHash  $([System.IO.Path]::GetFileName($SourceArchivePath))" | Set-Content -LiteralPath "$SourceArchivePath.sha256" -Encoding ascii
Write-Host "Source archive:    $SourceArchivePath"

& python (Join-Path $PSScriptRoot 'verify-archives.py')
if ($LASTEXITCODE) { throw 'Archive verification failed' }
