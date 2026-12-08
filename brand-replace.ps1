# brand-replace.ps1 — Sprint 2 品牌批量替换：FluxDown → Cascade（排除 wire 契约敏感项）
# 敏感项保持原样：X-FluxDown-Token / X-FluxDown-Client / NotFluxDown / fluxdown.com 域名 /
#   crate 名（fluxdown_*）/ 路径（/api/v1/）/ 内部协议名（engine.lock 等）
$root = "D:\DSBot\DSBot-tmp\fluxdown-spike"
$files = Get-ChildItem $root -Recurse -File -Include *.rs,*.md,*.toml,*.json,*.html,*.yml,*.xml,*.sh,*.py |
    Where-Object { $_.FullName -notmatch '\\(target|cargo-home|server\\target|promotion|node_modules|\\.git)\\' -and $_.FullName -notmatch '\\server\\(body-|Cargo)' }
$count = 0
foreach ($f in $files) {
    $orig = [System.IO.File]::ReadAllText($f.FullName)
    if ($orig -notmatch 'FluxDown') { continue }
    $new = $orig
    # 1) 保护敏感项（占位符替换，最后还原）
    $new = $new -replace 'X-FluxDown-Token', '__KEEP_XFLUXDOWN_TOKEN__'
    $new = $new -replace 'X-FluxDown-Client', '__KEEP_XFLUXDOWN_CLIENT__'
    $new = $new -replace 'NotFluxDown', '__KEEP_NOTFLUXDOWN__'
    $new = $new -replace 'X-FluxDown-Signature', '__KEEP_XFLUXDOWN_SIGNATURE__'
    $new = $new -replace 'https?://fluxdown\.com', '__KEEP_FLUXDOWN_COM__'
    $new = $new -replace 'fluxdown\.zerx\.dev', '__KEEP_FLUXDOWN_ZERX_DEV__'
    $new = $new -replace 'zerx-lab/FluxDown', '__KEEP_ZERXLAB_FLUXDOWN__'
    $new = $new -replace 'FluxDown', 'Cascade'
    # 2) 还原敏感项
    $new = $new -replace '__KEEP_XFLUXDOWN_TOKEN__', 'X-FluxDown-Token'
    $new = $new -replace '__KEEP_XFLUXDOWN_CLIENT__', 'X-FluxDown-Client'
    $new = $new -replace '__KEEP_NOTFLUXDOWN__', 'NotFluxDown'
    $new = $new -replace '__KEEP_XFLUXDOWN_SIGNATURE__', 'X-FluxDown-Signature'
    $new = $new -replace '__KEEP_FLUXDOWN_COM__', 'https://fluxdown.com'
    $new = $new -replace '__KEEP_FLUXDOWN_ZERX_DEV__', 'fluxdown.zerx.dev'
    $new = $new -replace '__KEEP_ZERXLAB_FLUXDOWN__', 'zerx-lab/FluxDown'
    if ($new -ne $orig) {
        [System.IO.File]::WriteAllText($f.FullName, $new)
        $count++
        Write-Host ("REPLACED: " + $f.FullName.Substring($root.Length+1))
    }
}
Write-Host "total files replaced: $count"
