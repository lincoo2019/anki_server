@echo off
chcp 65001 >nul 2>&1
cls
echo ================================================================
echo   Anki WebDAV Sync Server - Quick Setup
echo ================================================================
echo.

:menu
echo Please select an option:
echo.
echo   1. Create configuration file
echo   2. Validate configuration
echo   3. Run server
echo   4. Test server
echo   5. Show help
echo   6. Exit
echo.
set /p choice="Enter option (1-6): "

if "%choice%"=="1" goto create_config
if "%choice%"=="2" goto validate_config
if "%choice%"=="3" goto run_server
if "%choice%"=="4" goto test_server
if "%choice%"=="5" goto show_help
if "%choice%"=="6" goto end

echo Invalid option!
pause
goto menu

:create_config
echo.
echo ================================================================
echo   Create Configuration File
echo ================================================================
if exist config.toml (
    echo.
    echo WARNING: config.toml already exists!
    set /p overwrite="Overwrite? (y/n): "
    if /i not "%overwrite%"=="y" goto menu
)

copy config.example.toml config.toml >nul
if %errorlevel% equ 0 (
    echo.
    echo SUCCESS: config.toml created
    echo.
    echo Next steps:
    echo    1. Edit config.toml
    echo    2. Fill in your WebDAV server information
    echo    3. Set Anki sync username and password
    echo.
    set /p edit="Edit now? (y/n): "
    if /i "%edit%"=="y" (
        notepad config.toml
    )
) else (
    echo ERROR: Failed to create configuration file!
)
pause
goto menu

:validate_config
echo.
echo ================================================================
echo   Validate Configuration
echo ================================================================
if not exist config.toml (
    echo.
    echo ERROR: Configuration file does not exist!
    echo    Please create config file first (option 1)
    pause
    goto menu
)

echo.
python --version >nul 2>&1
if %errorlevel% neq 0 (
    echo WARNING: Python not detected
    echo    Config validation requires Python, but you can skip this step
    pause
    goto menu
)

python validate_config.py config.toml
echo.
pause
goto menu

:run_server
echo.
echo ================================================================
echo   Run Server
echo ================================================================

if not exist config.toml (
    echo.
    echo ERROR: Configuration file does not exist!
    echo    Please create config file first (option 1)
    pause
    goto menu
)

echo.
echo Starting server...
echo Server address: http://localhost:27701
echo Press Ctrl+C to stop
echo.
echo ================================================================
echo.

set CONFIG_PATH=config.toml
set RUST_LOG=anki_webdav_sync=info

cargo run --release

pause
goto menu

:test_server
echo.
echo ================================================================
echo   Test Server
echo ================================================================
echo.
python --version >nul 2>&1
if %errorlevel% neq 0 (
    echo ERROR: Python not detected
    echo    Test script requires Python
    echo.
    echo You can test manually:
    echo    curl http://localhost:27701/health
    pause
    goto menu
)

echo Testing server...
echo.
python test_server.py
echo.
pause
goto menu

:show_help
echo.
echo ================================================================
echo   Help Information
echo ================================================================
echo.
echo Documentation:
echo    README.md          - Project overview
echo    QUICKSTART.md      - Quick start guide
echo    SETUP.md           - Detailed setup guide
echo    ARCHITECTURE.md    - Architecture docs
echo.
echo Configuration Files:
echo    config.example.toml - Configuration template
echo    config.toml         - Actual config (need to create)
echo.
echo Quick Steps:
echo    1. Create config file (option 1)
echo    2. Edit config.toml, fill in WebDAV info
echo    3. Validate config (option 2, optional)
echo    4. Run server (option 3)
echo    5. Configure Anki client to use http://localhost:27701/
echo.
echo Common WebDAV Configurations:
echo.
echo    Nextcloud:
echo      url = "https://cloud.example.com/remote.php/dav/files/username"
echo.
echo    Jianguoyun:
echo      url = "https://dav.jianguoyun.com/dav"
echo.
echo Tips:
echo    - First run will download dependencies and compile (takes time)
echo    - Subsequent runs will be faster
echo    - Use HTTPS in production environment
echo.
pause
goto menu

:end
echo.
echo Thank you for using!
echo.
exit /b 0
