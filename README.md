# AI File Sorter Lite — Original UI Parity (Rust)

> **开发中的忠实复刻分支，尚未达到完整版功能等价。**

本分支针对 [lbg2002/ai-file-sorter](https://github.com/lbg2002/ai-file-sorter) 原 Qt 桌面产品（包含 feature/modern-review-smart-folders-20261010 的交互方向）进行界面与操作流程复刻。目标：保留用户熟悉的完整桌面工作流，仅删除本地 GGUF 模型下载、llama.cpp、CUDA/Vulkan 推理及相关重型依赖。Rust 负责目录扫描、远程 API 批量规划、文件移动/重命名与日志撤销；Tauri 2 + 系统 WebView 负责 UI。目前是原界面复刻，**不是直接复用原 Qt 源码，也不保证像素级一致**。

## 与原完整版对齐的操作流程

- **主窗口**：原版风格菜单栏、左侧文件资源管理器（导航、展开与拖动宽度）、文件夹路径、文件/目录独立勾选、AI/规则模式、精细/一致分类、白名单、分析按钮与原始文件列表。
- **审核与确认**：独立审核窗口，八列分别是处理、文件、类型、建议文件名、分类、子分类、校验状态和目标路径；逐项选择、编辑、高亮批量修改、预演、稍后继续、模型异常修复与确认执行。
- **设置**：OpenAI 兼容 API 地址、模型名称与列表、会话级 API Key、提示词、规则、白名单、深浅主题。规则支持扩展名简写、名称/路径/文件大小/类型字段与正则表达式。
- **本地文件预览**：主资源管理器和审核窗口均可打开只读文本与图片预览；对图片有 8 MB 限制，对文本仅读取前 128 KiB，不上传正文。
- **整批 AI**：一次扫描后将所有清单项（名称、类型、大小、已有文件夹）统一打包，单次请求 API 得到 JSON 分类/建议文件名。不会逐文件重复请求。
- **本地校验与撤销**：重复、遗漏、幻觉、非法路径、目标冲突、源修改检查；Linux 使用 renameat2(RENAME_NOREPLACE)，Windows 使用 MoveFileW；操作前持久化日志，两级目录与文件名改动也可撤销。

## 页面与排版（2026-10 原版对齐）

新版依然使用原 Qt 全功能分支的**信息层级和操作位置**，但不含任何 Qt 动态库。专用样式文件 web/parity.css 只改变 Tauri WebView 的界面，不增加 JS 框架依赖。

- 主窗口按照 **菜单栏 → 左侧可伸缩文件资源管理器 / 右侧路径栏 → 文件与递归选项 → 可展开文档/图片功能区 → AI/规则分类风格与一键整理 → 大面积文件表格 → 底部状态栏** 排列。桌面浏览器面板宽度记忆，长文件名省略显示，保持原版的表格密度。
- “审核与确认”独立宽弹窗，沿用原 Qt 设计的**八列、固定初始宽度与横向滚动**，支持搜索、按状态筛选、单项勾选、编辑分类/建议名、高亮批量修改、安全状态标记、移动路径预演与撤销。
- 现代化视觉处理仅针对字体、对比度、间距、文件图标、焦点反馈、阴影和对话框；不会替换为卡片式仪表盘，也不在页面增加冗余的固定解释区域。
- 快捷键：Ctrl+O 打开文件夹、Ctrl+B 显示/隐藏文件浏览器、Ctrl+R 刷新文件夹；Windows 支持相同组合键，macOS 键盘修饰键在前端自动适配。

## 尚未与原完整版对齐

- **递归扫描现已支持**（深度 ≤8 层、单批 ≤600 项），递归整理文件与顶层文件夹整体移动互斥，撤销保留原始相对路径。结构化工程文件夹的自动识别与保护策略仍需继续加强。
- 图像内容分析、文档正文提取的远程 API 模式尚未移植，相关选项禁用。
- 音视频元数据改名、完整文件预览缩略图、原版长期学习数据库、完整多语言本地化尚未移植。
- 白名单现为自定义分类目录列表，尚未达到原版树状智能白名单行为。
- 需要真实 Linux/Windows 截图、键盘交互测试和稳定性回归，不能视为最终完成。

**这些是明确的未完成事项，不会用无作用的按钮伪装已经实现。请先在测试文件夹中验证。**

## 构建

[GitHub Actions](https://github.com/lbg2002/ai-file-sorter/actions) 可查看 original-ui-parity 分支上的 Linux DEB/AppImage 与 Windows NSIS 自动构建。只有工作流真正成功，下载项才可视为构建产物。

Ubuntu 22.04+ / 26.04 环境：

    sudo apt install libwebkit2gtk-4.1-dev build-essential \
      libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev patchelf
    cd src-tauri
    # 使用 npm 预编译 Tauri CLI，省去编译 CLI 自身
    npx --yes @tauri-apps/cli@2 icon icons/source.svg
    cargo test
    cargo run

Windows 需要 Rust stable、MSVC C++ Build Tools、WebView2；CI 使用 Node 22 的预编译 Tauri CLI。

**测试建议**：临时目录 → 文件/目录勾选 → 规则/AI 规划 → 编辑子类与文件名 → 预演 → 执行 → 退出重启 → 撤销 → 故意制造冲突检测。

本项目沿用 [AGPL-3.0](LICENSE)。感谢原作者 [hyperfield/ai-file-sorter](https://github.com/hyperfield/ai-file-sorter)。

### Lite 测试分支的更新通道

在「帮助 → 检查更新」查看正式版及发布说明。点击「立即更新」会重新核对版本和 GitHub 资产摘要，下载并验证大小与 SHA-256，然后安装。Windows 启动 NSIS 静默安装并退出，Linux DEB 使用系统授权，AppImage 原子替换后需重启。

发布时请同步 Cargo.toml 和 tauri.conf.json 版本。使用独立标签 `lite-vX.Y.Z`，例如 `lite-v0.3.0`，在 GitHub 正式 Release 正文写本次变化。将现有工作流产物按下列格式重命名上传，确保资产 API 返回 sha256 digest。示例为 x86_64，ARM64 使用 arm64 替换 amd64。

- Windows NSIS 安装包 `filesort-lite_0.3.0_amd64.exe`
- Linux DEB `filesort-lite_0.3.0_amd64.deb`（包名 filesort-lite）
- Linux AppImage `filesort-lite_0.3.0_amd64.AppImage`

仅扫描本仓库最近 100 条发布记录，忽略草稿、预发布和其他客户端。GitHub 摘要用于校验完整性，不能代替独立代码签名。
