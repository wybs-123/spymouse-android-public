param([ValidateSet('Sleep','Home')][string]$Mode='Sleep', [string]$Label='background')
$ErrorActionPreference='Stop'
$adb='C:\Android\Sdk\platform-tools\adb.exe'
$serial='d18c2ea8'
$package='com.ea.spymouse_test'
$before=(& $adb -s $serial shell pidof $package).Trim()
if (!$before) { throw 'Start the game and reach a stable scene first.' }
$rotation=(& $adb -s $serial shell settings get system accelerometer_rotation).Trim()
try {
    if ($Mode -eq 'Sleep') { & $adb -s $serial shell input keyevent 223 }
    else { & $adb -s $serial shell input keyevent 3 }
    Start-Sleep -Seconds 4
    $after=(& $adb -s $serial shell pidof $package) -join ''
    & $adb -s $serial pull /sdcard/Android/data/com.ea.spymouse_test/files/touchHLE_log.txt (Join-Path $PSScriptRoot "../evidence/all-levels/$Label-runtime.txt")
    if ($after.Trim() -ne $before) { throw "FAIL: $Mode ended/replaced game process; before=$before after=$after" }
    if ((& $adb -s $serial shell settings get system accelerometer_rotation).Trim() -ne $rotation) { throw 'FAIL: rotation setting changed' }
    Write-Output "PASS: $Mode retained process $before and rotation setting $rotation. Foreground visual/audio recovery requires separate verification."
} finally {
    if ($Mode -eq 'Sleep') { & $adb -s $serial shell input keyevent 224 }
}
