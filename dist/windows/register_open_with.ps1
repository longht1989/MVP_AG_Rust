$ErrorActionPreference = "Stop"

$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$exePath = Join-Path $scriptDir "LumiePlayer.exe"

if (-not (Test-Path $exePath)) {
    Write-Error "Khong tim thay file LumiePlayer.exe tai: $exePath"
    exit 1
}

$exeName = "LumiePlayer.exe"
$appRoot = "HKCU:\Software\Classes\Applications\$exeName"
$exts = @(".mp4", ".mov", ".mkv", ".avi", ".webm", ".flv", ".wmv", ".ts", ".m4v", ".mpg", ".mpeg")

New-Item -Path $appRoot -Force | Out-Null
Set-ItemProperty -Path $appRoot -Name "FriendlyAppName" -Value "LumiePlayer"

New-Item -Path "$appRoot\DefaultIcon" -Force | Out-Null
Set-ItemProperty -Path "$appRoot\DefaultIcon" -Name "(Default)" -Value "`"$exePath`",0"

New-Item -Path "$appRoot\shell\open\command" -Force | Out-Null
Set-ItemProperty -Path "$appRoot\shell\open" -Name "(Default)" -Value "Open with LumiePlayer"
Set-ItemProperty -Path "$appRoot\shell\open" -Name "FriendlyAppName" -Value "LumiePlayer"
Set-ItemProperty -Path "$appRoot\shell\open\command" -Name "(Default)" -Value "`"$exePath`" `"%1`""

New-Item -Path "$appRoot\SupportedTypes" -Force | Out-Null
foreach ($ext in $exts) {
    New-ItemProperty -Path "$appRoot\SupportedTypes" -Name $ext -Value "" -PropertyType String -Force | Out-Null
    $owlPath = "HKCU:\Software\Classes\$ext\OpenWithList\$exeName"
    New-Item -Path $owlPath -Force | Out-Null
}

# Notify Windows Shell to refresh Open With menu
$sig = @'
[DllImport("shell32.dll")]
public static extern void SHChangeNotify(int wEventId, uint uFlags, IntPtr dwItem1, IntPtr dwItem2);
'@
$shellType = Add-Type -MemberDefinition $sig -Name "LumieShellRefresh" -Namespace "Lumie" -PassThru
$shellType::SHChangeNotify(0x08000000, 0x0000, [IntPtr]::Zero, [IntPtr]::Zero)

Write-Host "Da them LumiePlayer vao menu Windows 'Open with' thanh cong!" -ForegroundColor Green
