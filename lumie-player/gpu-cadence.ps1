#requires -Version 7.0
# Independent desktop cadence check. Keep the test viewport visible and stationary.
param([ValidateRange(1,10)][int]$Runs=2)
$ErrorActionPreference='Stop'
$root=Join-Path $PSScriptRoot 'target'
$folder=New-Item -ItemType Directory -Path (Join-Path $root ("pace-"+(Get-Date -Format yyyyMMdd-HHmmss)))
$folder.FullName
$video=Join-Path $folder.FullName 'marker.mp4'
# Central patch cycles through 8 known gray levels, one per frame.
$filters=0..7 | ForEach-Object {
    $gray=([int](16+32*$_)).ToString('X2')*3
    "drawbox=x=800:y=400:w=320:h=280:color=0x${gray}:t=fill:enable='eq(mod(n,8),$_)'"
}
& (Join-Path $PSScriptRoot '../dist/windows/ffmpeg.exe') -v error -n -f lavfi -i 'testsrc2=s=1920x1080:r=60:d=10' -vf ($filters -join ',') -c:v libx264 -preset ultrafast -crf 16 -threads 6 $video
if($LASTEXITCODE){throw 'Marker encode failed'}
if(!('LumieCadence' -as [type])){
Add-Type -TypeDefinition @"
using System;
using System.Diagnostics;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class LumieCadence {
    [StructLayout(LayoutKind.Sequential)] struct Rect { public int l,t,r,b; }
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern IntPtr FindWindowEx(IntPtr parent,IntPtr after,string cls,string title);
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h,out Rect rect);
    [DllImport("user32.dll")] static extern IntPtr GetDC(IntPtr h);
    [DllImport("user32.dll")] static extern int ReleaseDC(IntPtr h, IntPtr dc);
    [DllImport("gdi32.dll")] static extern uint GetPixel(IntPtr dc,int x,int y);
    public static string[] Measure(IntPtr parent){
        IntPtr child=FindWindowEx(parent,IntPtr.Zero,"LumieVideoHostClass","LumieMpvHostA");
        Rect rc;
        if(child==IntPtr.Zero || !GetWindowRect(child,out rc) || rc.r-rc.l<100) throw new Exception("Missing video viewport");
        int x=(rc.r+rc.l)/2,y=(rc.b+rc.t)/2;
        var dc=GetDC(IntPtr.Zero);
        var samples=new List<string>{"us,gray"};
        try {
            var watch=Stopwatch.StartNew();
            while(watch.ElapsedMilliseconds<5500){
                uint pixel=GetPixel(dc,x,y);
                long us=watch.ElapsedTicks*1000000/Stopwatch.Frequency;
                if(pixel==0xffffffff) throw new Exception("Pixel unavailable");
                samples.Add(us+","+ (pixel & 255));
            }
        } finally { ReleaseDC(IntPtr.Zero,dc); }
        return samples.ToArray();
    }
}
"@
}
for($i=1;$i -le $Runs;$i++){
    $renderers=if($i%2){'gpu','gpu-next'}else{'gpu-next','gpu'}
    foreach($vo in $renderers){
        $base=Join-Path $folder.FullName "$i-$vo"
        $info=[Diagnostics.ProcessStartInfo]::new((Join-Path $root 'release/lumie-player.exe'))
        $info.UseShellExecute=$false
        $info.ArgumentList.Add($video)
        $info.Environment['LUMIE_GPU_LOG']="$base.jsonl"
        $info.Environment['LUMIE_GPU_MODE']='auto-safe'
        $info.Environment['LUMIE_GPU_VO']=$vo
        $null=$info.Environment.Remove('LUMIE_GPU_CAPTURE')
        $p=[Diagnostics.Process]::Start($info)
        Start-Sleep -Milliseconds 1700
        $p.Refresh()
        if(!$p.MainWindowHandle){throw 'Missing parent'}
        [LumieCadence]::Measure($p.MainWindowHandle) | Set-Content "$base.csv"
        if(!$p.WaitForExit(20000)){throw 'Player timeout'}
        $rows=Import-Csv "$base.csv"
        $events=@()
        $skips=0
        $prior=-1
        foreach($row in $rows){
            $level=[int][Math]::Floor([int]$row.gray / 32.0)
            if($prior -ne $level){
                if($prior -ge 0 -and ($prior+1)%8 -ne $level){$skips++}
                $events+=[long]$row.us
                $prior=$level
            }
        }
        if($events.Count -lt 250){throw 'Insufficient marker changes. Check visibility.'}
        $dt=@(for($j=2;$j -lt $events.Count;$j++){($events[$j]-$events[$j-1])/1000})
        $sorted=$dt | Sort-Object
        $last=Get-Content "$base.jsonl" -Tail 1 | ConvertFrom-Json
        if($last.sample -ne 8 -or $last.'current-vo' -ne $vo){throw 'Invalid renderer run'}
        [pscustomobject]@{Run="$i-$vo";Samples=$rows.Count;Intervals=$dt.Count;MeanMs=[math]::Round(($dt | Measure-Object -Average).Average,3);P95Ms=$sorted[[math]::Ceiling(.95*$dt.Count)-1];MaxMs=$sorted[-1];Discontinuities=$skips;Refresh=$last.'display-fps';Decoder=$last.'hwdec-current'} |
            Export-Csv (Join-Path $folder.FullName 'cadence.csv') -NoTypeInformation -Append
    }
}
Get-Content (Join-Path $folder.FullName 'cadence.csv')
