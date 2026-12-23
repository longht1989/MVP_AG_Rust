#requires -Version 7.0
param([Parameter(Mandatory)][string]$Folder)
$ErrorActionPreference = 'Stop'

function Get-MetricMean($Rows, $Key, $Scale = 1) {
    if (@($Rows | Where-Object { [string]::IsNullOrEmpty($_.$Key) }).Count) { return $null }
    [math]::Round(($Rows | Measure-Object -Property $Key -Average).Average / $Scale, 3)
}

foreach ($log in Get-ChildItem -LiteralPath $Folder -Filter '*.jsonl') {
    $records = Get-Content -LiteralPath $log.FullName | ForEach-Object { ConvertFrom-Json $_ }
    if ($records[-1].sample -ne 8) { throw "Incomplete capture $log" }
    $perf = @(Import-Csv -LiteralPath (Join-Path $Folder ($log.BaseName + '-perf.csv')))
    if ($perf.Count -lt 2) { throw "Insufficient samples $log" }
    $wall = [double]$perf[-1].seconds - [double]$perf[0].seconds
    $cpu = [double]$perf[-1].cpu - [double]$perf[0].cpu
    $result = [ordered]@{
        Run = $log.BaseName
        Samples = $perf.Count
        CPUcores = [math]::Round($cpu / $wall, 3)
        VideoDecode = Get-MetricMean $perf 'videodecode'
        GPU3D = Get-MetricMean $perf '3d'
        Copy = Get-MetricMean $perf 'copy'
        RAMMiB = Get-MetricMean $perf 'ram' 1MB
        VRAMMiB = Get-MetricMean $perf 'dedicated usage' 1MB
    }
    foreach ($group in $records | Group-Object id) {
        $rows = $group.Group
        $id = $group.Name
        if ($rows.Count -ne 9 -or $rows[0].sample -ne 0) { throw "Incomplete player $id in $log" }
        $result["Decoder$id"] = ($rows.'hwdec-current' | Select-Object -Unique) -join '/'
        $result["Playback$id"] = [math]::Round(([double]$rows[-1].'time-pos' - [double]$rows[0].'time-pos') / [double]$rows[-1].seconds, 3)
        foreach ($key in 'decoder-frame-drop-count','frame-drop-count','vo-delayed-frame-count') {
            $first = $rows[0].$key
            $last = $rows[-1].$key
            $result["$id-$key"] = if ($null -ne $first -and $null -ne $last) { [long]$last - [long]$first }
        }
    }
    [pscustomobject]$result
}
