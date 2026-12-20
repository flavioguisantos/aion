param([Parameter(Mandatory)][string]$Document, [string]$SchemaDirectory)
$ErrorActionPreference = 'Stop'
$revision = '55343ba19dee1785acf1ce9191540d5fd7b590db'
$hashes = @{
    'bom-1.6.schema.json' = '3E92DDDBC30CF7F6A02B80F0942B1A4CFD4FB1C26F1DFC4310AFA9D613CAFB93'
    'jsf-0.82.schema.json' = '8BAE002C25E723DB7EE1F26AFDE680AE1A2B1A8F6B4B4B0FD65DC3BECB090AAE'
    'spdx.schema.json' = 'BAA9D3BD1ED57B6751B0887EDEAD6B5063FF53FF7429CF85D476C6C94AF0166E'
}
function Read-CycloneSchema([string]$Name) {
    if ($SchemaDirectory) {
        $bytes = [IO.File]::ReadAllBytes((Join-Path $SchemaDirectory $Name))
    } else {
        $uri = "https://raw.githubusercontent.com/CycloneDX/specification/$revision/schema/$Name"
        $bytes = (Invoke-WebRequest $uri -TimeoutSec 30 -MaximumRetryCount 2).RawContentStream.ToArray()
    }
    if ([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)) -ne $hashes[$Name]) {
        throw "Unexpected CycloneDX schema digest for $Name"
    }
    return [Text.Encoding]::UTF8.GetString($bytes)
}
# Bundle external references locally. Keep the two signature definitions separate.
$schema = Read-CycloneSchema 'bom-1.6.schema.json' | ConvertFrom-Json -AsHashtable
$jsf = (Read-CycloneSchema 'jsf-0.82.schema.json').Replace('#/definitions/', '#/definitions/jsf/') | ConvertFrom-Json -AsHashtable
$spdx = Read-CycloneSchema 'spdx.schema.json' | ConvertFrom-Json -AsHashtable
$spdx.Remove('$id')
$schema.definitions.Add('spdxLicense', $spdx)
$schema.definitions.Add('jsf', $jsf.definitions)
$body = ($schema | ConvertTo-Json -Depth 100 -Compress).Replace('jsf-0.82.schema.json#/definitions/signature','#/definitions/jsf/signature').Replace('"spdx.schema.json"','"#/definitions/spdxLicense"')
$data = Get-Content -LiteralPath $Document -Raw
if (-not (Test-Json -Json $data -Schema $body)) { throw 'Invalid CycloneDX SBOM' }
$bad = $data | ConvertFrom-Json -AsHashtable
$bad.metadata.component.type = 'invalid'
if (Test-Json -Json ($bad | ConvertTo-Json -Depth 30) -Schema $body -ErrorAction SilentlyContinue) {
    throw 'Invalid component type accepted'
}
Write-Output 'CycloneDX 1.6 schema passed'
