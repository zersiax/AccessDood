#requires -Version 7.4
<#
.SYNOPSIS
    Builds AccessDood and creates the release downloads.

.DESCRIPTION
    Writes to the output folder:

    - AccessDood-Installer.exe, the Windows installer. It carries the mod files.
    - AccessDood-v<Version>.zip, the same files for installing by hand on Windows.
    - AccessDood-v<Version>-amm-windows.zip and AccessDood-v<Version>-amm-linux.zip, for the Accessibility Mod Manager.

.PARAMETER PrismDir
    The extracted Prism 1.0.0-rc1 Linux x64 release. It holds both prism.dll and the Wine bridges.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)] [string] $Version,
    [Parameter(Mandatory)] [string] $PrismDir,
    [string] $OutputDir = (Join-Path (Split-Path -Parent $PSScriptRoot) 'dist')
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$steamAppId = '803600'

if ((Get-Content -LiteralPath "$root\payload\Cargo.toml" -Raw) -notmatch "(?m)^version = `"$([regex]::Escape($Version))`"\r?$") {
    throw "Version $Version does not match payload\Cargo.toml."
}

Push-Location $root
# Keep this computer's folder names out of the published files.
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME '.cargo' }
$env:CARGO_ENCODED_RUSTFLAGS = @('-C', 'target-feature=+crt-static', "--remap-path-prefix=$root=AccessDood", "--remap-path-prefix=$cargoHome=cargo", "--remap-path-prefix=$HOME=home") -join [char]0x1f
try {
    cargo build --release --locked
    if ($LASTEXITCODE) { throw 'The build failed.' }
}
finally { Pop-Location; Remove-Item Env:CARGO_ENCODED_RUSTFLAGS }

$prism = Join-Path $PrismDir 'dynamic\release'
$release = Join-Path $root 'target\release'
$utf8 = [Text.UTF8Encoding]::new($false)

# Path in the game folder -> source file or bytes.
$files = [ordered]@{
    'dinput8.dll'                        = "$release\dinput8.dll"
    'd5_accessibility_payload.dll'       = "$release\d5_accessibility_payload.dll"
    'prism.dll'                          = "$prism\bin\prism.dll"
    'AccessDood/README.md'               = "$root\README.md"
    'AccessDood/LICENSE'                 = "$root\LICENSE"
    'AccessDood/THIRD_PARTY_NOTICES.md'  = "$root\THIRD_PARTY_NOTICES.md"
    'AccessDood/version.txt'             = $utf8.GetBytes("$Version`n")
    'AccessDood/Prism/NOTICE'            = "$PrismDir\NOTICE"
}
foreach ($file in Get-ChildItem -LiteralPath "$PrismDir\LICENSES" -Recurse -File) {
    $relative = [IO.Path]::GetRelativePath("$PrismDir\LICENSES", $file.FullName).Replace('\', '/')
    $files["AccessDood/Prism/LICENSES/$relative"] = $file.FullName
}

# Linux also needs Prism's Wine bridges: a placeholder beside prism.dll and its host module in a folder of its own.
$linuxFiles = [ordered]@{}
foreach ($name in $files.Keys) { $linuxFiles[$name] = $files[$name] }
foreach ($file in Get-ChildItem -LiteralPath "$prism\wine\placeholders" -Filter *.dll) { $linuxFiles[$file.Name] = $file.FullName }
foreach ($file in Get-ChildItem -LiteralPath "$prism\wine" -Filter *.dll.so) { $linuxFiles["AccessDood/prism-wine/$($file.Name)"] = $file.FullName }

function Get-Bytes($Source) { if ($Source -is [byte[]]) { , $Source } else { , [IO.File]::ReadAllBytes($Source) } }

function New-ReleaseZip {
    param([string] $Destination, [System.Collections.IDictionary] $Entries)
    $fixedTime = [DateTimeOffset]::new(2026, 1, 1, 0, 0, 0, [TimeSpan]::Zero)
    [string[]] $names = @($Entries.Keys)
    [Array]::Sort($names, [StringComparer]::Ordinal)
    $stream = [IO.File]::Create($Destination)
    try {
        $zip = [IO.Compression.ZipArchive]::new($stream, [IO.Compression.ZipArchiveMode]::Create)
        try {
            foreach ($name in $names) {
                $bytes = Get-Bytes $Entries[$name]
                $entry = $zip.CreateEntry($name, [IO.Compression.CompressionLevel]::Optimal)
                $entry.LastWriteTime = $fixedTime
                $output = $entry.Open()
                try { $output.Write($bytes, 0, $bytes.Length) } finally { $output.Dispose() }
            }
        }
        finally { $zip.Dispose() }
    }
    finally { $stream.Dispose() }
}

function New-ManagerZip {
    param([string] $Destination, [System.Collections.IDictionary] $Entries, [string] $Platform, $ProtonLaunch)
    $actions = @([ordered]@{ type = 'copyFolder'; sourceDir = 'AccessDood'; targetDir = 'AccessDood' })
    foreach ($name in $Entries.Keys | Where-Object { $_ -notmatch '/' }) {
        $actions += [ordered]@{ type = 'copyFile'; source = $name; target = $name }
    }
    $manifest = [ordered]@{
        gameId         = 'disgaea-5-complete'
        pluginId       = 'zersiax'
        modVersion     = $Version
        targetPlatform = $(if ($Platform) { $Platform })
        protonLaunch   = $ProtonLaunch
        xivLauncher    = $null
        installActions = $actions
        dependencies   = @()
        verify         = @()
        preInstall     = $null
        postInstall    = $null
        postUninstall  = $null
    }
    $all = [ordered]@{ 'manifest.json' = $utf8.GetBytes(($manifest | ConvertTo-Json -Depth 10) + "`n") }
    foreach ($name in $Entries.Keys) { $all["files/$name"] = $Entries[$name] }
    New-ReleaseZip -Destination $Destination -Entries $all
}

# The installer embeds the files with a checksum list, which it checks before writing anything.
$payload = Join-Path $root "obj\installer-payload-$([guid]::NewGuid().ToString('N'))"
$checksums = foreach ($name in $files.Keys) {
    $destination = Join-Path $payload $name.Replace('/', '\')
    New-Item -ItemType Directory -Force -Path (Split-Path -Parent $destination) | Out-Null
    [IO.File]::WriteAllBytes($destination, (Get-Bytes $files[$name]))
    '{0}  {1}' -f (Get-FileHash -LiteralPath $destination -Algorithm SHA256).Hash.ToLowerInvariant(), $name
}
[IO.File]::WriteAllText("$payload\SHA256SUMS.txt", ($checksums -join "`n") + "`n")
dotnet build "$root\installer\AccessDood.Installer.csproj" -c Release "-p:PayloadDir=$payload" "-p:Version=$Version" -nologo -v:q
if ($LASTEXITCODE) { throw 'The installer build failed.' }

New-Item -ItemType Directory -Force -Path $OutputDir | Out-Null
$installer = Join-Path $OutputDir 'AccessDood-Installer.exe'
Copy-Item -LiteralPath "$root\installer\bin\Release\net48\AccessDood-Installer.exe" -Destination $installer -Force
$manual = Join-Path $OutputDir "AccessDood-v$Version.zip"
New-ReleaseZip -Destination $manual -Entries $files
$windows = Join-Path $OutputDir "AccessDood-v$Version-amm-windows.zip"
New-ManagerZip -Destination $windows -Entries $files
$linux = Join-Path $OutputDir "AccessDood-v$Version-amm-linux.zip"
New-ManagerZip -Destination $linux -Entries $linuxFiles -Platform 'proton' -ProtonLaunch ([ordered]@{
        steamAppId       = $steamAppId
        gameDisplayName  = 'Disgaea 5 Complete'
        gameExecutable   = 'disgaea5.exe'
        launchMode       = 'direct'
        bridgeDirectory  = 'AccessDood/prism-wine'
        wineDllOverrides = @('dinput8=n,b')
    })

foreach ($file in $installer, $manual, $windows, $linux) {
    '{0}  {1}' -f (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant(), (Split-Path -Leaf $file)
}
