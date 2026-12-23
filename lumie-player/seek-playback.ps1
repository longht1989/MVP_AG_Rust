#requires -Version 7.0
param([switch]$Baseline,[string[]]$Cases=@('vfr-paused-dual','vfr-playing-single','vfr-playing-dual','cfr-playing-dual','vfr2-playing-dual'))
$ErrorActionPreference='Stop'
$root=Join-Path $PSScriptRoot 'target'
$exe=if($Baseline){'release/seek-p3-before.exe'}else{'release/lumie-player.exe'}
$folder=New-Item -ItemType Directory -Path (Join-Path $root ("scrub-"+(Get-Date -Format yyyyMMdd-HHmmss)))
$folder.FullName
foreach($case in $Cases){
    if($case -notmatch '^(vfr|vfr2|cfr)-(playing|paused)-(single|dual)$'){throw "Invalid case $case"}
    $vfr=$Matches[1] -ne 'cfr'
    $b=if($Matches[1] -eq 'vfr2'){'marker-c.mp4'}else{'marker-b.mp4'}
    $mode=$Matches[2]
    $dual=$Matches[3] -eq 'dual'
    $dest=New-Item -ItemType Directory -Path (Join-Path $folder.FullName $case)
    $info=[Diagnostics.ProcessStartInfo]::new((Join-Path $root $exe))
    $info.UseShellExecute=$false
    $a=if($vfr){'marker-a.mp4'}else{'bench4k.mp4'}
    $info.ArgumentList.Add((Resolve-Path "$root/$a").Path)
    if($dual){$info.ArgumentList.Add((Resolve-Path "$root/$b").Path)}
    $log=Join-Path $dest.FullName 'frames.jsonl'
    $info.Environment['LUMIE_SEEK_LOG']=$log
    $info.Environment['LUMIE_SEEK_PROBE']=$mode
    $null=$info.Environment.Remove('LUMIE_GPU_LOG')
    $null=$info.Environment.Remove('LUMIE_SEEK_SHOTS')
    if($vfr){$info.Environment['LUMIE_SEEK_SHOTS']=$dest.FullName}
    $proc=[Diagnostics.Process]::Start($info)
    if(!$proc.WaitForExit(60000) -or $proc.ExitCode -ne 0){throw "Failed $case"}
    $rows=@(Get-Content $log | ForEach-Object {ConvertFrom-Json $_})
    if($rows.Count -ne 12){throw "Incomplete $case"}
    "$case $($rows.Count)"
}
