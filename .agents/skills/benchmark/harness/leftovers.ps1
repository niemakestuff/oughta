# Lists bench processes not under a live run_batch: pid, parent (alive?), start time, command line.
$all = Get-CimInstance Win32_Process
$byId = @{}; foreach ($p in $all) { $byId[[int]$p.ProcessId] = $p }
foreach ($p in $all) {
  if (-not $p.CommandLine) { continue }
  if ($p.CommandLine -notmatch 'obench|server\.py|serve\.py|Temp\tmp') { continue }
  if ($p.Name -notmatch 'python|node|oughta|cargo|sh|bash') { continue }
  $chain = @(); $q = $p; $under = $false
  for ($i = 0; $i -lt 30 -and $q; $i++) {
    if ($q.CommandLine -match 'run_batch\.py') { $under = $true; break }
    $q = $byId[[int]$q.ParentProcessId]; if ($q) { $chain += $q.ProcessId }
  }
  if (-not $under) {
    $pp = [int]$p.ParentProcessId
    "{0} parent={1} alive={2} started={3} {4}" -f $p.ProcessId, $pp, [bool]$byId[$pp], $p.CreationDate, $p.CommandLine.Substring(0, [math]::Min(160, $p.CommandLine.Length))
  }
}
