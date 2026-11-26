$ErrorActionPreference = "Stop"

$exeName = "LumiePlayer.exe"
$appRoot = "HKCU:\Software\Classes\Applications\$exeName"
$exts = @(".mp4", ".mov", ".mkv", ".avi", ".webm", ".flv", ".wmv", ".ts", ".m4v", ".mpg", ".mpeg")

if (Test-Path $appRoot) {
    Remove-Item -Path $appRoot -Recurse -Force
}

foreach ($ext in $exts) {
    $owlPath = "HKCU:\Software\Classes\$ext\OpenWithList\$exeName"
    if (Test-Path $owlPath) {
        Remove-Item -Path $owlPath -Recurse -Force
    }
}

$sig = @'
[DllImport("shell32.dll")]
public static extern void SHChangeNotify(int wEventId, uint uFlags, IntPtr dwItem1, IntPtr dwItem2);
'@
$shellType = Add-Type -MemberDefinition $sig -Name "LumieShellRefreshUnreg" -Namespace "Lumie" -PassThru
$shellType::SHChangeNotify(0x08000000, 0x0000, [IntPtr]::Zero, [IntPtr]::Zero)

Write-Host "Da go LumiePlayer khoi menu Windows 'Open with'." -ForegroundColor Yellow
