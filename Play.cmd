@echo off
setlocal
cd /d "%~dp0"
if not defined GODOT if exist ".tools\godot.exe" set "GODOT=%CD%\.tools\godot.exe"
if not defined GODOT set "GODOT=godot"
if exist "%USERPROFILE%\.cargo\bin\cargo.exe" set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
cargo build --offline --locked --manifest-path engine\Cargo.toml
if errorlevel 1 goto failed
"%GODOT%" --path "%CD%\client" %*
if errorlevel 1 goto failed
exit /b 0
:failed
echo Check that Rust and Godot 4.8 are installed. See README.md.
pause
exit /b 1
