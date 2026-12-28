#requires -Version 7.5
param([string]$Python = $(if ($IsWindows) { "python" } else { "python3" }))

$ErrorActionPreference = "Stop"
Push-Location (Resolve-Path "$PSScriptRoot/..")
try {
    $PSNativeCommandUseErrorActionPreference = $true
    $version = & $Python -c "import tomllib; print(tomllib.load(open('rust-toolchain.toml','rb'))['toolchain']['channel'])"
    $rust = rustc --version
    if (-not $rust.StartsWith("rustc $version ")) { throw "Expected Rust $version, got $rust" }
    Write-Output "$rust on $([System.Runtime.InteropServices.RuntimeInformation]::OSDescription)"
    cargo fmt --all -- --check
    cargo build --workspace --locked
    cargo clippy --locked --workspace --all-targets -- -D warnings
    cargo test --workspace --locked
    & $Python -B tests/resource_cleanup.py --check
    & $Python -B tests/oci_index.py
    & $Python -I -B -S tests/supervisor_powercut.py
    if ($IsLinux) {
        & $Python -I -B -S tests/supervisor_nbd.py
    }
    & "$PSScriptRoot/conformance/contracts.ps1" -Python $Python
} finally {
    Pop-Location
}
