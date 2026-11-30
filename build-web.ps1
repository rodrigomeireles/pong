$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    $target = 'wasm32-unknown-unknown'
    $metadata = cargo metadata --locked --format-version 1 --filter-platform $target
    if ($LASTEXITCODE -ne 0) { throw 'cargo metadata failed' }
    $metadata = $metadata | ConvertFrom-Json
    $version = ($metadata.packages | Where-Object name -eq 'wasm-bindgen').version
    if (!(Get-Command wasm-bindgen -ErrorAction SilentlyContinue) -or
        (wasm-bindgen --version) -ne "wasm-bindgen $version") {
        throw "Install the matching CLI: cargo install wasm-bindgen-cli --version $version --locked"
    }

    cargo build --locked --release --target $target --bin pong
    if ($LASTEXITCODE -ne 0) { throw 'Wasm build failed' }
    $wasm = Join-Path $metadata.target_directory "$target/release/pong.wasm"
    $out = 'target/web'
    New-Item -ItemType Directory -Force $out | Out-Null
    wasm-bindgen --target web --out-name pong --no-typescript --out-dir $out $wasm
    if ($LASTEXITCODE -ne 0) { throw 'Binding generation failed' }
    Copy-Item web/index.html $out -Force
    Copy-Item assets $out -Recurse -Force
    Write-Host "Browser build ready in $out"
} finally {
    Pop-Location
}
