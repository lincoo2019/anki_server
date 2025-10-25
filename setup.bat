@echo off
chcp 65001 >nul
cls
echo ════════════════════════════════════════════════════════════════
echo   Anki WebDAV 同步服务器 - 快速设置
echo ════════════════════════════════════════════════════════════════
echo.

:menu
echo 请选择操作:
echo.
echo   1. 创建配置文件
echo   2. 验证配置
echo   3. 运行服务器
echo   4. 测试服务器
echo   5. 查看帮助
echo   6. 退出
echo.
set /p choice="请输入选项 (1-6): "

if "%choice%"=="1" goto create_config
if "%choice%"=="2" goto validate_config
if "%choice%"=="3" goto run_server
if "%choice%"=="4" goto test_server
if "%choice%"=="5" goto show_help
if "%choice%"=="6" goto end

echo 无效的选项！
pause
goto menu

:create_config
echo.
echo ════════════════════════════════════════════════════════════════
echo   创建配置文件
echo ════════════════════════════════════════════════════════════════
if exist config.toml (
    echo.
    echo ⚠️  警告: config.toml 已存在！
    set /p overwrite="是否覆盖? (y/n): "
    if /i not "%overwrite%"=="y" goto menu
)

copy config.example.toml config.toml >nul
if %errorlevel% equ 0 (
    echo.
    echo ✅ 配置文件已创建: config.toml
    echo.
    echo 📝 下一步:
    echo    1. 编辑 config.toml
    echo    2. 填入你的 WebDAV 服务器信息
    echo    3. 设置 Anki 同步用户名和密码
    echo.
    set /p edit="是否现在编辑? (y/n): "
    if /i "%edit%"=="y" (
        notepad config.toml
    )
) else (
    echo ❌ 创建配置文件失败！
)
pause
goto menu

:validate_config
echo.
echo ════════════════════════════════════════════════════════════════
echo   验证配置
echo ════════════════════════════════════════════════════════════════
if not exist config.toml (
    echo.
    echo ❌ 配置文件不存在！
    echo    请先创建配置文件 (选项 1)
    pause
    goto menu
)

echo.
python --version >nul 2>&1
if %errorlevel% neq 0 (
    echo ⚠️  未检测到 Python
    echo    配置验证需要 Python，但你可以跳过这一步
    pause
    goto menu
)

python validate_config.py config.toml
echo.
pause
goto menu

:run_server
echo.
echo ════════════════════════════════════════════════════════════════
echo   运行服务器
echo ════════════════════════════════════════════════════════════════

if not exist config.toml (
    echo.
    echo ❌ 配置文件不存在！
    echo    请先创建配置文件 (选项 1)
    pause
    goto menu
)

echo.
echo 正在启动服务器...
echo 服务器地址: http://localhost:27701
echo 按 Ctrl+C 停止服务器
echo.
echo ════════════════════════════════════════════════════════════════
echo.

set CONFIG_PATH=config.toml
set RUST_LOG=anki_webdav_sync=info

cargo run --release

pause
goto menu

:test_server
echo.
echo ════════════════════════════════════════════════════════════════
echo   测试服务器
echo ════════════════════════════════════════════════════════════════
echo.
python --version >nul 2>&1
if %errorlevel% neq 0 (
    echo ❌ 未检测到 Python
    echo    测试脚本需要 Python
    echo.
    echo 你可以手动测试:
    echo    curl http://localhost:27701/health
    pause
    goto menu
)

echo 正在测试服务器...
echo.
python test_server.py
echo.
pause
goto menu

:show_help
echo.
echo ════════════════════════════════════════════════════════════════
echo   帮助信息
echo ════════════════════════════════════════════════════════════════
echo.
echo 📚 文档文件:
echo    README.md          - 项目说明
echo    QUICKSTART.md      - 快速入门
echo    SETUP.md           - 详细配置指南
echo    ARCHITECTURE.md    - 架构文档
echo    开始使用.txt       - 使用说明
echo.
echo 🔧 配置文件:
echo    config.example.toml - 配置模板
echo    config.toml         - 实际配置 (需要创建)
echo.
echo 🚀 快速步骤:
echo    1. 创建配置文件 (选项 1)
echo    2. 编辑 config.toml，填入 WebDAV 信息
echo    3. 验证配置 (选项 2, 可选)
echo    4. 运行服务器 (选项 3)
echo    5. 配置 Anki 客户端使用 http://localhost:27701/
echo.
echo ⚙️  常见 WebDAV 配置:
echo.
echo    Nextcloud:
echo      url = "https://cloud.example.com/remote.php/dav/files/username"
echo.
echo    坚果云:
echo      url = "https://dav.jianguoyun.com/dav"
echo.
echo 💡 提示:
echo    - 首次运行会自动下载依赖和编译，需要一些时间
echo    - 编译完成后，再次运行会很快
echo    - 建议在生产环境使用 HTTPS
echo.
pause
goto menu

:end
echo.
echo 感谢使用！
echo.
exit /b 0
