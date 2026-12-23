#requires -Version 7.0
param(
    [Parameter(Mandatory)][string]$Video,
    [string]$VideoB,
    [ValidateRange(1,100)][int]$Runs=3,
    [switch]$Split,
    [switch]$Capture,
    [ValidateSet('gpu','gpu-next', IgnoreCase=$false)]
    [string[]]$Renderers=@('gpu'),
    [ValidateSet('auto-safe','no','d3d11va','d3d11va-copy','zero', IgnoreCase=$false)]
    [string[]]$Modes=@('auto-safe','no','d3d11va','d3d11va-copy','zero'),
    [string]$PresentMon
)
$ErrorActionPreference='Stop'
if ($Split -and !$VideoB) { throw 'Split requires VideoB' }
if ($Capture -and $VideoB) { throw 'Capture requires Single' }
if (($Renderers | Select-Object -Unique).Count -ne $Renderers.Count) { throw 'Duplicate renderer' }
if (($Modes | Select-Object -Unique).Count -ne $Modes.Count) { throw 'Duplicate mode' }
if ($PresentMon) { $PresentMon=(Resolve-Path -LiteralPath $PresentMon).Path }
$root=Join-Path $PSScriptRoot 'target'
$folder=New-Item -ItemType Directory -Path (Join-Path $root ("gpu-"+(Get-Date -Format yyyyMMdd-HHmmss)))
$folder.FullName
$files=@((Resolve-Path -LiteralPath $Video).Path)
if($VideoB){$files+=(Resolve-Path -LiteralPath $VideoB).Path}
foreach ($path in $files) {
    if (!(Test-Path -LiteralPath $path -PathType Leaf)) { throw "Invalid input $path" }
}
@{
    layout = if (!$VideoB) {'single'} elseif ($Split) {'split'} else {'side'}
    inputs = @($files | ForEach-Object { [IO.Path]::GetFileName($_) })
    os = [Environment]::OSVersion.VersionString
    cpuThreads = [Environment]::ProcessorCount
    renderers = $Renderers
    binarySHA256 = (Get-FileHash (Join-Path $root 'release/lumie-player.exe')).Hash
} | ConvertTo-Json | Set-Content (Join-Path $folder.FullName 'setup.json')
for($run=1;$run -le $Runs;$run++){
    for($i=0;$i -lt $Modes.Count;$i++){
        $mode=$Modes[($i+$run-1)%$Modes.Count]
      for($j=0;$j -lt $Renderers.Count;$j++){
        $vo=$Renderers[($j+$run-1)%$Renderers.Count]
        $base=Join-Path $folder.FullName "$run-$mode-$vo"
        $info=[Diagnostics.ProcessStartInfo]::new((Join-Path $root 'release/lumie-player.exe'))
        $info.UseShellExecute=$false
        foreach($file in $files){$info.ArgumentList.Add($file)}
        $info.Environment['LUMIE_GPU_LOG']="$base.jsonl"
        $info.Environment['LUMIE_GPU_MODE']=$mode
        $info.Environment['LUMIE_GPU_VO']=$vo
        $null=$info.Environment.Remove('LUMIE_GPU_CAPTURE')
        if($Capture){$info.Environment['LUMIE_GPU_CAPTURE']='1'}
        $info.Environment['LUMIE_GPU_LAYOUT']=if($Split){'split'}else{'side'}
        $p=[Diagnostics.Process]::Start($info)
        $id=$p.Id
        if($PresentMon){
            $pm=Start-Process -FilePath $PresentMon -WindowStyle Hidden -PassThru -ArgumentList "-session_name Lumie$id -process_id $id -output_file `"$base.csv`" -timed 11 -terminate_after_timed -terminate_on_proc_exit" -RedirectStandardError "$base.err" -RedirectStandardOutput "$base.out"
        }
        Start-Sleep -Milliseconds 900
        if(!$p.HasExited){
            $sets=Get-Counter -Counter "\GPU Engine(pid_$id*)\Utilization Percentage","\GPU Process Memory(pid_$id*)\Dedicated Usage" -MaxSamples 7 -ErrorAction Continue | ForEach-Object {
                if(!$p.HasExited){
                    $p.Refresh()
                    $row=[ordered]@{seconds=((Get-Date)-$p.StartTime).TotalSeconds;cpu=$p.TotalProcessorTime.TotalSeconds;ram=$p.WorkingSet64}
                    foreach($key in '3d','videodecode','copy','dedicated usage'){
                        $valid = @($_.CounterSamples | Where-Object {
                            $_.Status -in 0,1 -and ($_.InstanceName.EndsWith("_engtype_$key") -or $_.Path.EndsWith("\$key"))
                        })
                        $row[$key]=if ($valid.Count) { ($valid | Measure-Object CookedValue -Sum).Sum }
                    }
                    [pscustomobject]$row
                }
            }
            $sets | Export-Csv "$base-perf.csv" -NoTypeInformation
        }
        if(!$p.WaitForExit(22000)){throw "Timeout PID $id"}
        if($PresentMon){
            $null=$pm.WaitForExit(4000)
            if(!(Test-Path "$base.csv")){Write-Warning "No PresentMon trace. See $base.err"}
        }
        $last=Get-Content "$base.jsonl" -Tail 1 | ConvertFrom-Json
        if($last.error -or $last.sample -ne 8){throw "Incomplete $base $($last.error)"}
        if($Capture -and !(Test-Path "$base.png")){throw "Missing capture $base"}
        "$run $mode $vo $($last.'hwdec-current') $($last.'time-pos')"
      }
    }
}
& (Join-Path $PSScriptRoot 'gpu-report.ps1') -Folder $folder.FullName |
    Export-Csv (Join-Path $folder.FullName 'summary.csv') -NoTypeInformation
