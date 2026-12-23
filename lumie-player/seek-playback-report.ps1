#requires -Version 7.0
param([Parameter(Mandatory)][string]$Folder)
$ErrorActionPreference='Stop'
$root=Join-Path $PSScriptRoot 'target'
function Read-LumieMarker([string]$Path) {
    $bitmap=[Drawing.Bitmap]::new($Path)
    try {
        $value=0
        foreach($bit in 0..9){
            $color=$bitmap.GetPixel([int](($bit+0.5)*$bitmap.Width/10),[int]($bitmap.Height/2))
            if($color.R -gt 32 -and $color.R -lt 220){throw "Unreadable marker $Path"}
            if($color.R -ge 220){$value+=1 -shl $bit}
        }
        return $value
    } finally {$bitmap.Dispose()}
}
function Get-LumiePts($Pts,[int]$Tick){
    # ffprobe CSV timestamps have microsecond precision.
    $time=$Tick/60.0+0.000001
    for($i=$Pts.Count-1;$i -ge 0;$i--){
        if($Pts[$i] -le $time){return [int][Math]::Round(60*$Pts[$i])}
    }
    throw 'No frame covering target'
}
$a=Get-Content -Raw "$root/marker-a.mp4.json" | ConvertFrom-Json
$b=Get-Content -Raw "$root/marker-b.mp4.json" | ConvertFrom-Json
foreach($dir in Get-ChildItem -Directory -LiteralPath $Folder){
    $vfr=$dir.Name.StartsWith('vfr')
    $trackB=if($dir.Name.StartsWith('vfr2')){Get-Content -Raw "$root/marker-c.mp4.json" | ConvertFrom-Json}else{$b}
    foreach($row in (Get-Content "$($dir.FullName)/frames.jsonl" | ConvertFrom-Json)){
        $tick=$row.target_tick
        $wantedA=if($vfr){Get-LumiePts $a $tick}else{$tick}
        $wantedB=if($row.dual){Get-LumiePts $trackB ($tick-30)}
        $actualA=if($vfr){Read-LumieMarker "$($dir.FullName)/$($row.trial)-0.png"}else{[math]::Round($row.positions[0]*60)}
        $actualB=if($row.dual){
            if($vfr){Read-LumieMarker "$($dir.FullName)/$($row.trial)-1.png"}else{[math]::Round($row.positions[1]*60)}
        }
        $skew=if($row.dual -and $row.playing){
            foreach($sample in $row.samples){[math]::Round([math]::Abs($sample[0]-0.5-$sample[1])*1000,3)}
        }
        [pscustomobject]@{
            Case=$dir.Name;Trial=$row.trial;Tick=$tick;ExpectedA=$wantedA;ActualA=$actualA;ExpectedB=$wantedB;ActualB=$actualB
            Correct=($row.settled -and $actualA -eq $wantedA -and (!$row.dual -or $actualB -eq $wantedB))
            StateOK=($row.paused -notcontains $row.playing)
            ReadyMs=[math]::Round($row.latency_ms,2);SkewMs=$skew -join '|';SeeksB=$row.seeks[1]
        }
    }
}
