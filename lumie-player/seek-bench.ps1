#requires -Version 7.0
param([switch]$Baseline,[ValidateRange(1,20)][int]$Runs=1,[switch]$VerifyFrames)
$ErrorActionPreference='Stop'
$exe=if($Baseline){'seek-baseline.exe'}else{'lumie-player.exe'}
$folder=New-Item -ItemType Directory -Path (Join-Path $PSScriptRoot ("target/seek-"+(Get-Date -Format yyyyMMdd-HHmmss)))
$folder.FullName
function Read-LumieRgb48([string]$Path) {
    $start=[Diagnostics.ProcessStartInfo]::new((Join-Path $PSScriptRoot '../dist/windows/ffmpeg.exe'))
    $start.UseShellExecute=$false
    $start.CreateNoWindow=$true
    $start.RedirectStandardOutput=$true
    foreach($arg in '-v','error','-i',$Path,'-pix_fmt','rgb48le','-f','rawvideo','-'){
        $start.ArgumentList.Add($arg)
    }
    $proc=[Diagnostics.Process]::Start($start)
    $buf=[IO.MemoryStream]::new()
    try {
        $proc.StandardOutput.BaseStream.CopyTo($buf)
        $proc.WaitForExit()
        if($proc.ExitCode -or !$buf.Length){throw "Invalid capture $Path"}
        return ,$buf.ToArray()
    } finally { $proc.Dispose(); $buf.Dispose() }
}
if($VerifyFrames -and !('LumieRgb' -as [type])){
    Add-Type @'
public static class LumieRgb {
    public static int MaxDelta(byte[] a, byte[] b) {
        if(a.Length != b.Length) throw new System.ArgumentException("Frame size mismatch");
        int peak = 0;
        for(int i=0;i<a.Length;i+=2) {
            int delta = System.BitConverter.ToUInt16(a,i)-System.BitConverter.ToUInt16(b,i);
            peak = System.Math.Max(peak,System.Math.Abs(delta));
        }
        return peak;
    }
}
'@
}
if($VerifyFrames -and ($Runs -ne 1 -or $Baseline)){throw 'VerifyFrames uses one candidate run'}
if(!(Test-Path "$PSScriptRoot/target/bench4k.mp4")){throw 'Generate the 10 s 4K60 fixture first'}
foreach($run in 1..$Runs){
    foreach($layout in 'single','dual'){
      $passes=if($VerifyFrames){'drag','reference'}else{'latency'}
      foreach($pass in $passes){
        $log=Join-Path $folder.FullName "$run-$pass-$layout.jsonl"
        $info=[Diagnostics.ProcessStartInfo]::new((Join-Path $PSScriptRoot "target/release/$exe"))
        $info.UseShellExecute=$false
        $info.ArgumentList.Add((Resolve-Path "$PSScriptRoot/target/bench4k.mp4").Path)
        if($layout -eq 'dual'){$info.ArgumentList.Add((Resolve-Path "$PSScriptRoot/../test_samples/sample_B_60fps.mp4").Path)}
        $info.Environment['LUMIE_SEEK_LOG']=$log
        foreach($key in 'LUMIE_GPU_LOG','LUMIE_SEEK_REFERENCE','LUMIE_SEEK_SHOTS'){
            $null=$info.Environment.Remove($key)
        }
        if($VerifyFrames){
            $shots=New-Item -ItemType Directory -Path (Join-Path $folder.FullName "$layout-$pass")
            $info.Environment['LUMIE_SEEK_SHOTS']=$shots.FullName
            if($pass -eq 'reference'){$info.Environment['LUMIE_SEEK_REFERENCE']='1'}
        }
        $p=[Diagnostics.Process]::Start($info)
        if(!$p.WaitForExit(40000)){throw "Timeout $log"}
        $rows=@(Get-Content $log | ForEach-Object { ConvertFrom-Json $_ })
        if($rows.Count -ne 12){throw "Incomplete $log"}
        "$run $layout $pass correct=$(@($rows | Where-Object correct).Count)"
        if(!$Baseline -and @($rows | Where-Object correct).Count -ne 12){throw "Incorrect frame $log"}
      }
      if($VerifyFrames){
        $files=@(Get-ChildItem "$($folder.FullName)/$layout-drag/*.png")
        $expected=if($layout -eq 'single'){12}else{24}
        if($files.Count -ne $expected){throw 'Incomplete capture'}
        $peak=0
        foreach($file in $files){
            $ref=Join-Path $folder.FullName "$layout-reference/$($file.Name)"
            if(!$file.Length -or (Get-FileHash $file.FullName).Hash -ne (Get-FileHash $ref).Hash){
                $delta=[LumieRgb]::MaxDelta((Read-LumieRgb48 $file.FullName),(Read-LumieRgb48 $ref))
                $peak=[Math]::Max($peak,$delta)
                if($delta -gt 1){throw "Mismatch $file delta=$delta"}
            }
        }
        "$layout $expected frames, max RGB16 delta=$peak"
      }
    }
}
