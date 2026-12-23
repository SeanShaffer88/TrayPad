<div align="center">

<img src="../traypad-icon.png" alt="TrayPad" width="112">

# TrayPad

[English](../../README.md) · [Español](README.es.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · [日本語](README.ja.md) · **简体中文**

</div>

![TrayPad 1.5.0 窗口，包含黑色编辑器、红色色条与底部选项卡按钮](../traypad-1.5.0-screenshot.png)

**常驻 Windows 11 x64 通知区域的记事本。**

AMOLED 黑色编辑器，可自定义强调色条和无标签选项卡。TrayPad 在本地工作，无遥测数据，不需要互联网连接。

> 本快速指南为机器翻译，尚待审校。文档翻译并不意味着应用界面已本地化。详细英语手册仍是正式参考。

## 下载与安装

请使用最新稳定版。本指南介绍 TrayPad 1.5.0。

[最新稳定版](https://github.com/SeanShaffer88/TrayPad/releases/latest)

- [Windows Setup](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/TrayPad-v1.5.0-x64-Setup.exe)
- [独立 ZIP](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/TrayPad-v1.5.0-windows-x64.zip)
- [SHA-256 校验文件](https://github.com/SeanShaffer88/TrayPad/releases/download/v1.5.0/SHA256SUMS.txt)

仅从官方 GitHub 发布页面下载，并与公开的 SHA-256 比较。Setup 安装负载使用 AppWrap 签名，而非 Windows Authenticode 签名。请勿自动绕过警告；若无法验证来源或文件，请停止。哈希一致仅验证文件完整性，而非独立认证发布者身份。

Setup 为当前用户安装。登录时启动是可选项，默认未勾选；启用后 TrayPad 以编辑器隐藏状态在通知区域启动。也可解压 ZIP 并运行 `TrayPad.exe`，无需安装。两者均保存到 `%APPDATA%\TrayPad\`；ZIP 不在可执行文件旁维护独立的数据目录。

## 快速使用

- 单击通知区域图标显示/隐藏；右键可选择 Always On Top 或 Exit TrayPad。
- 窗口固定在工作区域右下角。拖动顶部色条调整高度、左侧色条调整宽度。双击顶部可卷起/恢复，右键可选颜色。Apply 保存，Cancel 恢复。
- + 添加选项卡；双击切换纯文本/可编辑 Markdown。白点表示 Markdown，不是完整 Markdown 渲染器。中键关闭；+ 旁撤销箭头恢复最近三项，重启后仍可恢复。
- X 或 Esc 保存并隐藏；通知图标不可用时最小化。Exit TrayPad 正常退出。输入时自动保存。

**快捷键**

- 全选 / 字号 / 重置: `Ctrl + A`, `Ctrl + scroll`, `Ctrl + 0`.
- 添加 / 切换 / 恢复选项卡: `Ctrl + T`, `Ctrl + Tab`, `Ctrl + Shift + Tab`, `Ctrl + Shift + T`.
- 卷起 / 颜色 / 大小（左 Alt）: `Ctrl + left Alt + R`, `Ctrl + left Alt + C`, `Ctrl + left Alt + arrows`. AltGr: Right Alt.

## 更新与笔记安全

验证兼容的更新仅显示进度，保留快捷方式/启动选项，正常关闭应用以保存。如果之前正在运行，会恢复原有显示或隐藏状态；之前已关闭则保持关闭。不兼容安装需检查。写入前发生失败时 Setup 可重新启动验证过的旧版应用；不要强制关闭进程，也不要假定更新成功。

通过已安装的应用卸载会保留笔记和设置，包括已关闭选项卡。降级前备份 `%APPDATA%\TrayPad\`；旧版可执行文件无法读取 v3 选项卡清单。被锁定或无法读取的笔记不会被替换。保存失败时复制修改，或解除锁定后按 Esc 重试。

1.5.0 原生测试验证了可见/隐藏/关闭状态，以及合成测试笔记和快捷方式的保留。在已验证场景未观察到终端窗口，但不保证所有 Windows 配置。实际不同 DPI 的物理显示器仍需单独测试。

[完整手册（英语）](../../README.md) · [安装与更新](../../README.md#install-or-run-without-setup) · [本地数据](../../README.md#local-data) · [更新日志](../../CHANGELOG.md) · [MIT 许可证](../../LICENSE)

<!-- Source: TrayPad main 3f93ca425cee1092903d0d3e7e362aad45f575a2 and README pilot; machine translated, review pending. -->
