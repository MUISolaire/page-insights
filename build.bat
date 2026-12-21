@echo off
rem Builds the Rust core to WebAssembly and puts it in the extension folder.
rem Double-click this file, or run it from a terminal.
setlocal
cd /d "%~dp0"

where cargo >nul 2>nul
if errorlevel 1 (
  echo Rust is not installed yet. Install it from https://rustup.rs then run this again.
  pause
  exit /b 1
)

echo [1/3] Making sure the WebAssembly target is installed...
rustup target add wasm32-unknown-unknown || goto :fail

echo [2/3] Compiling Rust to WebAssembly...
cargo build --release --target wasm32-unknown-unknown --manifest-path page-insights-core\Cargo.toml || goto :fail

echo [3/3] Copying page_insights.wasm into the extension folder...
copy /y "page-insights-core\target\wasm32-unknown-unknown\release\page_insights_core.wasm" "extension\page_insights.wasm" >nul || goto :fail

echo.
echo Built! Now in Chrome:
echo   1. Go to chrome://extensions
echo   2. Turn on "Developer mode" (top right)
echo   3. Click "Load unpacked" and choose the "extension" folder next to this file
echo After later rebuilds, just press the reload arrow on the extension's card.
echo.
pause
exit /b 0

:fail
echo.
echo Build failed - see the messages above.
pause
exit /b 1
