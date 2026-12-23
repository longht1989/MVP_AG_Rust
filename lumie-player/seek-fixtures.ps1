#requires -Version 7.0
$ErrorActionPreference='Stop'
$dir=Join-Path $PSScriptRoot 'target'
foreach($track in 'a','b','c'){
    $video=Join-Path $dir "marker-$track.mp4"
    # Binary time marker: ten cells spanning the width at the vertical center.
    $boxes=@('drawbox=x=0:y=480:w=1920:h=120:color=black:t=fill')
    foreach($bit in 0..9){
        $mask=1 -shl $bit
        $boxes+="drawbox=x=$($bit*192):y=480:w=192:h=120:color=white:t=fill:enable='bitand(n,$mask)'"
    }
    $gop=if($track -eq 'a'){120}else{47}
    if($track -eq 'a'){
        $boxes+="select='if(lt(mod(n,180),60),1,if(lt(mod(n,180),120),not(mod(n,2)),not(mod(n,3))))'"
    }
    if($track -eq 'c'){
        $boxes+="select='if(lt(mod(n,120),60),not(mod(n,2)),1)'"
    }
    if(!(Test-Path $video)){
        & "$PSScriptRoot/../dist/windows/ffmpeg.exe" -v error -n -f lavfi -i 'testsrc2=size=1920x1080:rate=60:duration=10' -vf ($boxes -join ',') -fps_mode vfr -c:v libx264 -preset veryfast -threads 8 -g $gop -sc_threshold 0 -crf 18 $video
        if($LASTEXITCODE){throw "encode failed"}
    }
    $pts=@(& "$PSScriptRoot/../dist/windows/ffprobe.exe" -v error -select_streams v:0 -show_entries frame=best_effort_timestamp_time -of csv=p=0 $video | Where-Object {$_ -match '^\d'} | ForEach-Object {[double]($_.Split(',')[0])})
    if($LASTEXITCODE -or $pts.Count -lt 300){throw 'Invalid video timestamps'}
    $pts | ConvertTo-Json -Compress | Set-Content "$video.json"
    "$track $($pts.Count) frames, last PTS $($pts[-1])"
}
