param([Parameter(Mandatory)][string]$Report, [ValidateSet("release-report","server-build","server-test","server-oci")][string]$SchemaName = "release-report")
$ErrorActionPreference = "Stop"
$schema = "$PSScriptRoot/../../schemas/$SchemaName.schema.json"
$data = Get-Content -LiteralPath $Report -Raw
if (-not (Test-Json -Json $data -SchemaFile $schema)) { throw "Invalid build report" }
$bad = ($data | ConvertFrom-Json)
$bad.verified = $true
if (Test-Json -Json ($bad | ConvertTo-Json -Depth 8) -SchemaFile $schema -ErrorAction SilentlyContinue) {
    throw "Invalid verification claim accepted"
}
