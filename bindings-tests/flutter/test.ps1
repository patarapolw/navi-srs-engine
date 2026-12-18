# Generates the flutter_rust_bridge bindings, builds the library and runs the
# Dart tests. Run from this folder: ./test.ps1
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

dart pub get
if ($LASTEXITCODE) { exit $LASTEXITCODE }
flutter_rust_bridge_codegen generate
if ($LASTEXITCODE) { exit $LASTEXITCODE }
cargo build --release --manifest-path rust/Cargo.toml
if ($LASTEXITCODE) { exit $LASTEXITCODE }
dart test
exit $LASTEXITCODE
