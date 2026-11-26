$ErrorActionPreference = "Stop"

$exeName = "LumiePlayer.exe"
$progId = "LumiePlayer.Video"
$appRoot = "HKCU:\Software\Classes\Applications\$exeName"
$progRoot = "HKCU:\Software\Classes\$progId"
$exts = @(".mp4", ".mov", ".mkv", ".avi", ".webm", ".flv", ".wmv", ".ts", ".m4v", ".mpg", ".mpeg")

foreach ($k in @($appRoot, $progRoot, "HKCU:\Software\LumiePlayer")) {
    if (Test-Path $k) { Remove-Item -Path $k -Recurse -Force }
}
if (Test-Path "HKCU:\Software\RegisteredApplications") {
    Remove-ItemProperty -Path "HKCU:\Software\RegisteredApplications" -Name "LumiePlayer" -ErrorAction SilentlyContinue
}

foreach ($ext in $exts) {
    Remove-ItemProperty -Path "HKCU:\Software\Classes\$ext\OpenWithProgids" -Name $progId -ErrorAction SilentlyContinue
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
