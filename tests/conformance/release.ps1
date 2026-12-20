param([Parameter(Mandatory)][string]$Report)
$ErrorActionPreference = "Stop"
$schema = "$PSScriptRoot/../../schemas/release-report.schema.json"
$data = Get-Content -LiteralPath $Report -Raw
if (-not (Test-Json -Json $data -SchemaFile $schema)) { throw "Invalid release report" }
$bad = ($data | ConvertFrom-Json)
$bad.verified = $true
if (Test-Json -Json ($bad | ConvertTo-Json -Depth 8) -SchemaFile $schema -ErrorAction SilentlyContinue) {
    throw "Invalid verification claim accepted"
}
