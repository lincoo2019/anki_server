#!/bin/bash

# Anki WebDAV 同步服务器 - 快速设置脚本

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# 清屏
clear

# 显示欢迎信息
echo "════════════════════════════════════════════════════════════════"
echo "  Anki WebDAV 同步服务器 - 快速设置"
echo "════════════════════════════════════════════════════════════════"
echo ""

# 主菜单函数
show_menu() {
    echo "请选择操作:"
    echo ""
    echo "  1. 创建配置文件"
    echo "  2. 验证配置"
    echo "  3. 运行服务器"
    echo "  4. 测试服务器"
    echo "  5. 安装系统服务 (需要 sudo)"
    echo "  6. 查看帮助"
    echo "  7. 退出"
    echo ""
    read -p "请输入选项 (1-7): " choice
    
    case $choice in
        1) create_config ;;
        2) validate_config ;;
        3) run_server ;;
        4) test_server ;;
        5) install_service ;;
        6) show_help ;;
        7) exit 0 ;;
        *) echo -e "${RED}无效的选项！${NC}" ; sleep 2 ; show_menu ;;
    esac
}

# 创建配置文件
create_config() {
    echo ""
    echo "════════════════════════════════════════════════════════════════"
    echo "  创建配置文件"
    echo "════════════════════════════════════════════════════════════════"
    
    if [ -f "config.toml" ]; then
        echo ""
        echo -e "${YELLOW}⚠️  警告: config.toml 已存在！${NC}"
        read -p "是否覆盖? (y/n): " overwrite
        if [ "$overwrite" != "y" ] && [ "$overwrite" != "Y" ]; then
            show_menu
            return
        fi
    fi
    
    cp config.example.toml config.toml
    if [ $? -eq 0 ]; then
        echo ""
        echo -e "${GREEN}✅ 配置文件已创建: config.toml${NC}"
        echo ""
        echo "📝 下一步:"
        echo "   1. 编辑 config.toml"
        echo "   2. 填入你的 WebDAV 服务器信息"
        echo "   3. 设置 Anki 同步用户名和密码"
        echo ""
        read -p "是否现在编辑? (y/n): " edit
        if [ "$edit" = "y" ] || [ "$edit" = "Y" ]; then
            ${EDITOR:-nano} config.toml
        fi
    else
        echo -e "${RED}❌ 创建配置文件失败！${NC}"
    fi
    
    echo ""
    read -p "按回车继续..."
    show_menu
}

# 验证配置
validate_config() {
    echo ""
    echo "════════════════════════════════════════════════════════════════"
    echo "  验证配置"
    echo "════════════════════════════════════════════════════════════════"
    
    if [ ! -f "config.toml" ]; then
        echo ""
        echo -e "${RED}❌ 配置文件不存在！${NC}"
        echo "   请先创建配置文件 (选项 1)"
        echo ""
        read -p "按回车继续..."
        show_menu
        return
    fi
    
    echo ""
    if ! command -v python3 &> /dev/null; then
        echo -e "${YELLOW}⚠️  未检测到 Python${NC}"
        echo "   配置验证需要 Python，但你可以跳过这一步"
    else
        python3 validate_config.py config.toml
    fi
    
    echo ""
    read -p "按回车继续..."
    show_menu
}

# 运行服务器
run_server() {
    echo ""
    echo "════════════════════════════════════════════════════════════════"
    echo "  运行服务器"
    echo "════════════════════════════════════════════════════════════════"
    
    if [ ! -f "config.toml" ]; then
        echo ""
        echo -e "${RED}❌ 配置文件不存在！${NC}"
        echo "   请先创建配置文件 (选项 1)"
        echo ""
        read -p "按回车继续..."
        show_menu
        return
    fi
    
    echo ""
    echo "正在启动服务器..."
    echo "服务器地址: http://localhost:27701"
    echo "按 Ctrl+C 停止服务器"
    echo ""
    echo "════════════════════════════════════════════════════════════════"
    echo ""
    
    export CONFIG_PATH=config.toml
    export RUST_LOG=anki_webdav_sync=info
    
    cargo run --release
    
    echo ""
    read -p "按回车继续..."
    show_menu
}

# 测试服务器
test_server() {
    echo ""
    echo "════════════════════════════════════════════════════════════════"
    echo "  测试服务器"
    echo "════════════════════════════════════════════════════════════════"
    echo ""
    
    if ! command -v python3 &> /dev/null; then
        echo -e "${RED}❌ 未检测到 Python${NC}"
        echo "   测试脚本需要 Python"
        echo ""
        echo "你可以手动测试:"
        echo "   curl http://localhost:27701/health"
    else
        echo "正在测试服务器..."
        echo ""
        python3 test_server.py
    fi
    
    echo ""
    read -p "按回车继续..."
    show_menu
}

# 安装系统服务
install_service() {
    echo ""
    echo "════════════════════════════════════════════════════════════════"
    echo "  安装系统服务"
    echo "════════════════════════════════════════════════════════════════"
    echo ""
    
    if [ ! -f "config.toml" ]; then
        echo -e "${RED}❌ 配置文件不存在！${NC}"
        echo "   请先创建配置文件 (选项 1)"
        echo ""
        read -p "按回车继续..."
        show_menu
        return
    fi
    
    # 检查是否是 systemd 系统
    if ! command -v systemctl &> /dev/null; then
        echo -e "${RED}❌ 未检测到 systemd${NC}"
        echo "   此功能仅支持使用 systemd 的 Linux 系统"
        echo ""
        read -p "按回车继续..."
        show_menu
        return
    fi
    
    echo "这将安装服务到系统，需要 sudo 权限"
    echo ""
    read -p "是否继续? (y/n): " confirm
    if [ "$confirm" != "y" ] && [ "$confirm" != "Y" ]; then
        show_menu
        return
    fi
    
    echo ""
    echo "正在构建发布版本..."
    cargo build --release
    
    if [ $? -eq 0 ]; then
        echo "正在安装..."
        sudo make install-service
        
        if [ $? -eq 0 ]; then
            echo ""
            echo -e "${GREEN}✅ 服务安装成功！${NC}"
            echo ""
            echo "常用命令:"
            echo "  查看状态: sudo systemctl status anki-webdav-sync"
            echo "  启动服务: sudo systemctl start anki-webdav-sync"
            echo "  停止服务: sudo systemctl stop anki-webdav-sync"
            echo "  查看日志: sudo journalctl -u anki-webdav-sync -f"
        else
            echo -e "${RED}❌ 服务安装失败${NC}"
        fi
    else
        echo -e "${RED}❌ 构建失败${NC}"
    fi
    
    echo ""
    read -p "按回车继续..."
    show_menu
}

# 显示帮助
show_help() {
    echo ""
    echo "════════════════════════════════════════════════════════════════"
    echo "  帮助信息"
    echo "════════════════════════════════════════════════════════════════"
    echo ""
    echo "📚 文档文件:"
    echo "   README.md          - 项目说明"
    echo "   QUICKSTART.md      - 快速入门"
    echo "   SETUP.md           - 详细配置指南"
    echo "   ARCHITECTURE.md    - 架构文档"
    echo ""
    echo "🔧 配置文件:"
    echo "   config.example.toml - 配置模板"
    echo "   config.toml         - 实际配置 (需要创建)"
    echo ""
    echo "🚀 快速步骤:"
    echo "   1. 创建配置文件 (选项 1)"
    echo "   2. 编辑 config.toml，填入 WebDAV 信息"
    echo "   3. 验证配置 (选项 2, 可选)"
    echo "   4. 运行服务器 (选项 3)"
    echo "   5. 配置 Anki 客户端使用 http://localhost:27701/"
    echo ""
    echo "⚙️  常见 WebDAV 配置:"
    echo ""
    echo "   Nextcloud:"
    echo "     url = \"https://cloud.example.com/remote.php/dav/files/username\""
    echo ""
    echo "   坚果云:"
    echo "     url = \"https://dav.jianguoyun.com/dav\""
    echo ""
    echo "💡 提示:"
    echo "   - 首次运行会自动下载依赖和编译，需要一些时间"
    echo "   - 编译完成后，再次运行会很快"
    echo "   - 建议在生产环境使用 HTTPS"
    echo ""
    read -p "按回车继续..."
    show_menu
}

# 启动主菜单
show_menu
