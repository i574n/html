param(
    $fast,
    $ScriptDir = $PSScriptRoot
)
Set-Location $ScriptDir
$ErrorActionPreference = "Stop"
. deps/spiral/scripts/core.ps1
. deps/spiral/lib/spiral/lib.ps1

$units = 'html_model', 'html_inline', 'html_table', 'html_parse', 'html_render', 'html_pages', 'html_walk'
$notebooks = @($units | ForEach-Object { $unit = $_; Get-ChildItem $unit -Filter *.spi | Where-Object BaseName -ne $unit } | ForEach-Object { '--path'; $_.FullName })

$crates = @($units | ForEach-Object { @{ Spi = "$_/$_.spi"; Rs = "$_/$($_ -replace '^html_', '').rs"; Name = "html/$($_ -replace '^html_', '')" } }) + @(@{ Spi = 'markdown/entry.spi'; Rs = 'markdown/entry.rs'; Name = 'html/markdown' }, @{ Spi = 'cli/html.spi'; Rs = 'cli/html.rs'; Name = 'html/cli' })
foreach ($c in $crates) {
    if (!(BuildSpiral $c.Spi $c.Rs $c.Name)) { throw "RUST-FAILED $($c.Name) / compile" }
}

if (!$fast) {
    $env:SPIRAL_CELLS_MEMO = '0'
    $roots = @($env:SPIRAL_CELLS_ROOT, (Join-Path '..' 'rig' 'apps' 'cells'), (Join-Path 'deps' 'spiral' 'apps' 'cells')) | Where-Object { $_ }
    $runner = @($roots | ForEach-Object { Join-Path $_ 'run_grimoire.ps1'; Join-Path $_ 'spi' 'run_grimoire.ps1' } | Where-Object { Test-Path $_ } | ForEach-Object { (Resolve-Path $_).Path }) | Select-Object -First 1
    if (!$runner) { throw "build.ps1 / no Cells runner (run_grimoire.ps1) under: $($roots -join ', ')" }
    Push-Location (Split-Path $runner)
    try { $cells = @(& pwsh -NoProfile -File $runner --gate @notebooks 2>&1 | ForEach-Object { "$_" }); $cellsExit = $LASTEXITCODE }
    finally { Pop-Location }
    $cells | ForEach-Object { Write-Output "build.ps1 / cells / $_" }
    if ($cellsExit -ne 0) { throw "build.ps1 / Spiral test cells exited $cellsExit" }
    if (!($cells -match '^spiral-tests total')) { throw "build.ps1 / Spiral test cells printed no spiral-tests total line" }
}

{ cargo build --release } | Invoke-Block
$cargoTarget = (cargo metadata --format-version 1 --no-deps | ConvertFrom-Json).target_directory
if (!$cargoTarget) { throw "RUST-FAILED html / cargo metadata found no target directory" }

Remove-Item dist -Recurse -Force -ErrorAction Ignore
New-Item -ItemType Directory -Force -Path dist | Out-Null
Copy-Item -Force (Join-Path $cargoTarget 'release' "html$(_exe)") (Join-Path 'dist' "html$(_exe)")
{ & (Join-Path 'dist' "html$(_exe)") --self-test } | Invoke-Block

if (!$fast -and ($env:CI -or $env:UI_WINDOW_CHECK)) {
    $uiTarget = Join-Path $cargoTarget 'ui_window'
    $wbgVersion = ((Get-Content ui_window/web/Cargo.toml) -match '^wasm-bindgen = ' | Select-Object -First 1) -replace '^wasm-bindgen = "=?([^"]+)"$', '$1'
    $wbg = (Get-Command wasm-bindgen -ErrorAction Ignore).Source
    if (!$wbg -or "$(& $wbg --version)" -ne "wasm-bindgen $wbgVersion") {
        { cargo install wasm-bindgen-cli --version $wbgVersion --locked --root (Join-Path $uiTarget 'wbg') } | Invoke-Block
        $wbg = Join-Path $uiTarget 'wbg' 'bin' "wasm-bindgen$(_exe)"
    }
    { cargo build --release --target wasm32-unknown-unknown --manifest-path ui_window/web/Cargo.toml --target-dir $uiTarget } | Invoke-Block
    { cargo build --release --manifest-path ui_window/host/Cargo.toml --target-dir $uiTarget } | Invoke-Block
    $page = Join-Path $uiTarget 'page'
    Remove-Item $page -Recurse -Force -ErrorAction Ignore
    { & $wbg --target web --out-dir $page (Join-Path $uiTarget 'wasm32-unknown-unknown' 'release' 'ui_window_web.wasm') } | Invoke-Block
    $click = '<script>setTimeout(() => { const s = document.querySelector("span"); if (s) s.click(); }, 6000);</script>'
    Set-Content (Join-Path $page 'index.html') (Get-Content -Raw ui_window/web/index.html).Replace('</body>', "$click`n</body>") -NoNewline
    $xvfb = $null
    if ($IsLinux -and !$env:DISPLAY) {
        $xvfb = Start-Process Xvfb ':99', '-screen', '0', '800x600x24', '-nolisten', 'tcp' -PassThru
        $env:DISPLAY = ':99'
        foreach ($i in 1..50) { if (Test-Path /tmp/.X11-unix/X99) { break }; Start-Sleep -Milliseconds 200 }
    }
    if ($IsLinux -and $env:NIX_LDFLAGS) {
        $nixLibs = @($env:NIX_LDFLAGS -split '\s+' | Where-Object { $_ -like '-L*' } | ForEach-Object { $_.Substring(2) })
        $env:LD_LIBRARY_PATH = (@($nixLibs) + @("$env:LD_LIBRARY_PATH" -split ':' | Where-Object { $_ })) -join ':'
    }
    $env:UI_WINDOW_DIR = $page
    $env:UI_WINDOW_SECONDS = '25'
    $windowOut = Join-Path $uiTarget 'window.out'
    $window = Start-Process (Join-Path $uiTarget 'release' "ui_window_host$(_exe)") -PassThru -NoNewWindow -RedirectStandardOutput $windowOut -RedirectStandardError (Join-Path $uiTarget 'window.err')
    $exited = $window.WaitForExit(120000)
    if (!$exited) { Stop-Process -Id $window.Id -Force }
    if ($xvfb) {
        try { $xvfb.Kill() } catch { Write-Output "build.ps1 / ui_window / Xvfb $($xvfb.Id) left running: $($_.Exception.Message)" }
        Remove-Item Env:DISPLAY
    }
    $seen = @(Get-Content $windowOut -ErrorAction Ignore)
    $seen | ForEach-Object { Write-Output "build.ps1 / ui_window / $_" }
    if (!$exited -or $window.ExitCode -ne 0) {
        $hostErr = @(Get-Content (Join-Path $uiTarget 'window.err') -ErrorAction Ignore | Select-Object -Last 5) -join ' | '
        throw "build.ps1 / ui_window / the host did not exit by itself with rc 0 (exited $exited); window.err: $hostErr"
    }
    foreach ($n in 0, 1) { if (!($seen -match ('^WINDOW-TEXT "?{0}(\\n)?\+"?$' -f $n))) { throw "build.ps1 / ui_window / no WINDOW-TEXT $n+ after the click" } }
    Write-Output "build.ps1 / ui_window / window check passed: 0+ then 1+ after a click, the host exited by itself"
}

$generated = @(Get-ChildItem (@('cli', 'markdown') + $units) -Filter *.rs | ForEach-Object { [pscustomobject]@{ Path = $_.FullName; Lines = @(Get-Content $_.FullName).Count } } | Sort-Object Lines -Descending)
Write-Output "build.ps1 / largest generated file / $($generated[0].Lines) lines / $($generated[0].Path)"
if ($generated[0].Lines -gt 1000) { throw "build.ps1 / 1000-line gate: $($generated[0].Path) has $($generated[0].Lines) lines" }
Write-Output "HTML-OK"
