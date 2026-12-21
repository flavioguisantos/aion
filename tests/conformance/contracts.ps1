param([string]$Python = "python")
$ErrorActionPreference = "Stop"
# Negative fixtures intentionally return nonzero statuses, checked below.
$PSNativeCommandUseErrorActionPreference = $false
$root = (Resolve-Path "$PSScriptRoot/../..").Path
$bin = Join-Path $root $(if ($IsWindows) { "target/debug/aion.exe" } else { "target/debug/aion" })
function Assert-Contract([string]$Schema, [string]$Payload, [bool]$Valid) {
    $accepted = Test-Json -Json $Payload -SchemaFile "$root/schemas/$Schema.schema.json" -ErrorAction SilentlyContinue
    if ($accepted -ne $Valid) { throw "Unexpected $Schema result for $Payload" }
}
$work = Join-Path $root "target/contract-$([guid]::NewGuid())"
New-Item -ItemType Directory -Path $work | Out-Null
Push-Location $work
try {
    & $bin new hello
    if ($LASTEXITCODE) { throw "new failed" }
    $manifest = & $Python -c "import json,tomllib; print(json.dumps(tomllib.load(open('hello/aion.toml','rb'))))"
    if ($LASTEXITCODE) { throw "TOML parsing failed" }
    Assert-Contract project-manifest $manifest $true
    Assert-Contract project-manifest ($manifest.Replace('src/main.aion','../bad')) $false
    $server = & $Python -c "import json,tomllib,sys; print(json.dumps(tomllib.load(open(sys.argv[1],'rb'))))" "$root/templates/server/aion.toml"
    if ($LASTEXITCODE) { throw "Server TOML parsing failed" }
    Assert-Contract project-manifest $server $true
    $shop = & $Python -c "import json,tomllib,sys; print(json.dumps(tomllib.load(open(sys.argv[1],'rb'))))" "$root/examples/shared-cart/server/aion.toml"
    if ($LASTEXITCODE) { throw "Cart TOML parsing failed" }
    Assert-Contract project-manifest $shop $true
    & $bin new shop --template cart-server
    if ($LASTEXITCODE) { throw "Cart creation failed" }
    $unlocked = & $bin sbom shop --json
    if ($LASTEXITCODE -ne 1 -or ($unlocked | ConvertFrom-Json).diagnostics[0].code -ne 'E-LOCK-001') { throw "Unlocked SBOM accepted" }
    $unsupported = & $bin sbom hello --json
    if ($LASTEXITCODE -ne 1 -or ($unsupported | ConvertFrom-Json).diagnostics[0].code -ne 'E-SERVER-001') { throw "CLI SBOM accepted" }
    & $bin lock shop
    if ($LASTEXITCODE) { throw "Lock failed" }
    & $Python -I -B "$root/tests/sbom.py" $bin
    if ($LASTEXITCODE) { throw "SBOM checks failed" }
    $audit = & $bin audit shop --dependencies --capabilities --json
    if ($LASTEXITCODE) { throw "Audit failed" }
    Assert-Contract server-audit $audit $true
    Assert-Contract server-audit ($audit.Replace('"target":"linux-x86_64"','"target":"linux-arm64"')) $false
    Assert-Contract server-audit ($audit.Replace('"verified":false','"verified":true')) $false
    Assert-Contract server-audit ($audit.Replace('not_run','passed')) $false
    Assert-Contract server-audit ($audit.Replace('127.0.0.1','0.0.0.0')) $false
    Assert-Contract server-audit ($audit.Replace('"license"', '"unknown"')) $false
    $scan = & $Python -I -B "$root/tests/osv.py" $bin
    if ($LASTEXITCODE) { throw "OSV tests failed" }
    Assert-Contract server-audit $scan $true
    Assert-Contract server-audit ($scan.Replace('"schema_version":"1.1"','"schema_version":"1.0"')) $false
    Assert-Contract server-audit ($scan.Replace('"findings"', '"missing"')) $false
    $metricsManifest = $server | ConvertFrom-Json -AsHashtable
    $metricsAudit = $audit | ConvertFrom-Json -AsHashtable
    foreach ($address in '127.0.0.1:1024', '127.0.0.1:65535', '127.0.0.1:1023', '127.0.0.1:65536', '0.0.0.0:9090') {
        $valid = $address -in '127.0.0.1:1024', '127.0.0.1:65535'
        $metricsManifest.capabilities.server.metrics_listen = $address
        $metricsAudit.capabilities.metrics_listen = $address
        Assert-Contract project-manifest ($metricsManifest | ConvertTo-Json -Depth 10) $valid
        Assert-Contract server-audit ($metricsAudit | ConvertTo-Json -Depth 10) $valid
    }
    Assert-Contract project-manifest ($shop.Replace('receipts','../receipts')) $false
    Assert-Contract project-manifest ($shop.Replace('pricing','other')) $false
    Assert-Contract project-manifest ($shop.Replace('true','false')) $false
    Assert-Contract project-manifest ($server.Replace('127.0.0.1','0.0.0.0')) $false
    Assert-Contract project-manifest ($server.Replace('linux-x86_64','linux-arm64')) $true
    Assert-Contract project-manifest ($server.Replace('linux-x86_64','wasm32-wasip1')) $false
    $cart = "$root/tests/projects/cart"
    $linked = "$root/examples/shared-cart"
    foreach ($path in "$cart/aion.toml", "$cart/packages/pricing/aion.toml", "$linked/aion.toml", "$linked/packages/pricing/aion.toml") {
        $doc = & $Python -c "import json,tomllib,sys; print(json.dumps(tomllib.load(open(sys.argv[1],'rb'))))" $path
        if ($LASTEXITCODE) { throw "Project TOML parsing failed" }
        Assert-Contract project-manifest $doc $true
    }
    Assert-Contract project-manifest ($doc.Replace('wasm32-wasip1','linux-x86_64')) $false
    Assert-Contract project-manifest ($doc.Replace('core','invalid')) $false
    foreach ($case in (Get-Content "$linked/release-tests.json" -Raw | ConvertFrom-Json)) {
        $result = & $bin probe $linked --target linux-x86_64 eval $case[0] $case[1]
        if ($LASTEXITCODE -or $result -cne $case[2]) { throw "Cart mismatch for $case" }
    }
    $frozen = & $bin check $cart --locked --json
    if ($LASTEXITCODE) { throw "Frozen cart failed" }
    Assert-Contract diagnostic $frozen $true
    $target = Get-Content -Raw "$PSScriptRoot/target.json"
    Assert-Contract target $target $true
    Assert-Contract target ($target.Replace('planned','certified')) $false
    $mcp = & $Python -I -B "$root/tests/mcp.py" $bin
    $expected = if ($IsWindows -or $IsLinux) { 4 } else { 3 }
    if ($LASTEXITCODE -or $mcp.Count -ne $expected) { throw "MCP stdio tests failed" }
    foreach ($descriptor in $mcp[0..2]) { Assert-Contract target $descriptor $true }
    if ($IsWindows -or $IsLinux) {
        Assert-Contract workflow-report $mcp[3] $true
        $report = $mcp[3] | ConvertFrom-Json -AsHashtable
        $report.roles[0].gates[0].path = 'unexpected'
        Assert-Contract workflow-report ($report | ConvertTo-Json -Depth 10) $false
        $report = $mcp[3] | ConvertFrom-Json -AsHashtable
        $report.history = @()
        Assert-Contract workflow-report ($report | ConvertTo-Json -Depth 10) $false
    }
    Write-Output 'MCP stdio and output contracts passed'
    $legacy = & $bin check --syntax-only hello/src/main.aion --json
    if ($LASTEXITCODE) { throw "Legacy syntax failed" }
    Assert-Contract diagnostic $legacy $true
    Assert-Contract diagnostic ($legacy.Replace('"syntax"','"semantic"')) $false
    $duplicate = & $bin check "$root/tests/compile-fail/duplicate.aion" --json
    if ($LASTEXITCODE -ne 1) { throw "Duplicate binding accepted" }
    Assert-Contract diagnostic $duplicate $true
    Assert-Contract diagnostic ($duplicate.Replace('"semantic"','"syntax"')) $false
    Assert-Contract diagnostic ($duplicate.Replace('"related"','"unknown"')) $false
    $transfer = & $bin check "$root/tests/compile-pass/transfer.aion" --json
    if ($LASTEXITCODE) { throw "Transfer rejected" }
    Assert-Contract diagnostic $transfer $true
    $moved = & $bin check "$root/tests/compile-fail/moved.aion" --json
    if ($LASTEXITCODE -ne 1 -or ($moved | ConvertFrom-Json).diagnostics[0].code -ne 'E-OWN-001') { throw "Missing move diagnostic" }
    Assert-Contract diagnostic $moved $true
    # Finish with the successful invocation so the calling shell also sees exit 0.
    foreach ($case in @('missing', "$root/tests/compile-fail/semicolon.aion", "$root/tests/compile-fail/character.aion", 'hello/src/main.aion')) {
        $result = & $bin check $case --json
        $expected = if ($case -eq 'missing') { 3 } elseif ($case -like 'hello/*') { 0 } else { 1 }
        if ($LASTEXITCODE -ne $expected) { throw "Unexpected exit for $case" }
        Assert-Contract diagnostic $result $true
        Assert-Contract diagnostic ($result.Replace('"semantic"','"invalid"')) $false
    }
    Write-Output 'Manifest, target and diagnostic contracts passed'
} finally {
    Pop-Location
    foreach ($path in 'shop/packages/pricing/src/lib.aion','shop/packages/pricing/src','shop/packages/pricing/aion.toml',
        'shop/packages/pricing','shop/packages','shop/src/main.aion','shop/src','shop/aion.toml','shop/aion.lock','shop',
        'hello/src/main.aion','hello/aion.toml','hello/src','hello') {
        $item = Join-Path $work $path
        if (Test-Path -LiteralPath $item) { Remove-Item -LiteralPath $item }
    }
    Remove-Item -LiteralPath $work
}
