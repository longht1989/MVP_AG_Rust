$ErrorActionPreference = "Stop"

$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$exePath = Join-Path $scriptDir "LumiePlayer.exe"

if (-not (Test-Path $exePath)) {
    Write-Error "Khong tim thay file LumiePlayer.exe tai: $exePath"
    exit 1
}

$exeName = "LumiePlayer.exe"
$progId = "LumiePlayer.Video"
$appRoot = "HKCU:\Software\Classes\Applications\$exeName"
$progRoot = "HKCU:\Software\Classes\$progId"
$capRoot = "Software\LumiePlayer\Capabilities"
$exts = @(".mp4", ".mov", ".mkv", ".avi", ".webm", ".flv", ".wmv", ".ts", ".m4v", ".mpg", ".mpeg")
$iconVal = "`"$exePath`",0"
$cmdVal = "`"$exePath`" `"%1`""

# 1. Register ProgID
New-Item -Path $progRoot -Force | Out-Null
Set-ItemProperty -Path $progRoot -Name "(Default)" -Value "LumiePlayer Video File"
Set-ItemProperty -Path $progRoot -Name "FriendlyTypeName" -Value "LumiePlayer Video File"
New-Item -Path "$progRoot\DefaultIcon" -Force | Out-Null
Set-ItemProperty -Path "$progRoot\DefaultIcon" -Name "(Default)" -Value $iconVal
New-Item -Path "$progRoot\shell\open\command" -Force | Out-Null
Set-ItemProperty -Path "$progRoot\shell" -Name "(Default)" -Value "open"
Set-ItemProperty -Path "$progRoot\shell\open" -Name "(Default)" -Value "Open with LumiePlayer"
Set-ItemProperty -Path "$progRoot\shell\open" -Name "FriendlyAppName" -Value "LumiePlayer"
Set-ItemProperty -Path "$progRoot\shell\open" -Name "Icon" -Value $iconVal
Set-ItemProperty -Path "$progRoot\shell\open\command" -Name "(Default)" -Value $cmdVal

# 2. Register Capabilities & RegisteredApplications
New-Item -Path "HKCU:\$capRoot\FileAssociations" -Force | Out-Null
Set-ItemProperty -Path "HKCU:\$capRoot" -Name "ApplicationName" -Value "LumiePlayer"
Set-ItemProperty -Path "HKCU:\$capRoot" -Name "ApplicationDescription" -Value "LumiePlayer - Video Inspection & Comparison"
New-Item -Path "HKCU:\Software\RegisteredApplications" -Force | Out-Null
Set-ItemProperty -Path "HKCU:\Software\RegisteredApplications" -Name "LumiePlayer" -Value $capRoot

# 3. Register Applications\LumiePlayer.exe
New-Item -Path $appRoot -Force | Out-Null
Set-ItemProperty -Path $appRoot -Name "FriendlyAppName" -Value "LumiePlayer"
Set-ItemProperty -Path $appRoot -Name "ApplicationCompany" -Value "LumiePlayer"
New-Item -Path "$appRoot\DefaultIcon" -Force | Out-Null
Set-ItemProperty -Path "$appRoot\DefaultIcon" -Name "(Default)" -Value $iconVal
New-Item -Path "$appRoot\shell\open\command" -Force | Out-Null
Set-ItemProperty -Path "$appRoot\shell\open" -Name "(Default)" -Value "Open with LumiePlayer"
Set-ItemProperty -Path "$appRoot\shell\open" -Name "FriendlyAppName" -Value "LumiePlayer"
Set-ItemProperty -Path "$appRoot\shell\open" -Name "Icon" -Value $iconVal
Set-ItemProperty -Path "$appRoot\shell\open\command" -Name "(Default)" -Value $cmdVal
New-Item -Path "$appRoot\SupportedTypes" -Force | Out-Null

# 4. Bind Extensions via OpenWithProgids (REG_NONE 0-byte) + SupportedTypes + FileAssociations + OpenWithList
foreach ($ext in $exts) {
    New-ItemProperty -Path "$appRoot\SupportedTypes" -Name $ext -Value "" -PropertyType String -Force | Out-Null
    New-ItemProperty -Path "HKCU:\$capRoot\FileAssociations" -Name $ext -Value $progId -PropertyType String -Force | Out-Null

    $owpKey = "HKCU:\Software\Classes\$ext\OpenWithProgids"
    New-Item -Path $owpKey -Force | Out-Null
    New-ItemProperty -Path $owpKey -Name $progId -Value ([byte[]]@()) -PropertyType None -Force | Out-Null

    $owlPath = "HKCU:\Software\Classes\$ext\OpenWithList\$exeName"
    New-Item -Path $owlPath -Force | Out-Null
}

$sig = @'
[DllImport("shell32.dll")]
public static extern void SHChangeNotify(int wEventId, uint uFlags, IntPtr dwItem1, IntPtr dwItem2);
'@
$shellType = Add-Type -MemberDefinition $sig -Name "LumieShellRefresh" -Namespace "Lumie" -PassThru
$shellType::SHChangeNotify(0x08000000, 0x0000, [IntPtr]::Zero, [IntPtr]::Zero)

Write-Host "Da them LumiePlayer vao menu Windows 'Open with' thanh cong!" -ForegroundColor Green
