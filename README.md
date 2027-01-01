# SPYmouse 3.2.0 正式版

这是历史版本。需要高清地图、角色和房间的玩家可前往[最新发布页](https://github.com/wybs-123/spymouse-android-public/releases/latest)。

[下载 3.2.0 APK](https://github.com/wybs-123/spymouse-android-public/releases/download/v3.2.0/spy-mouse-3.2.0.apk) · [SHA-256 校验文件](https://github.com/wybs-123/spymouse-android-public/releases/download/v3.2.0/SHA256SUMS-3.2.0.txt)

## 更新内容

- 补齐 UTF-32 小端、大端和带字节序标记的文本解码，处理 `Unimplemented encoding: 0x9c000100` 错误，遇到非法字符或不完整数据时返回失败。
- 关闭离线地图中的“评价应用”入口。普通提示、成就和暂停窗口保持不变。
- 保留地图图片加载修复、成就预览、中文关卡名、结算音乐、全屏恢复和正常的关卡解锁及奶酪消耗规则。

## 安装与升级

- 适用于支持 `arm64-v8a` 的 Android 设备，建议使用 Android 6.0 及以上系统。
- 从较早的正式版升级时请先备份存档，然后覆盖安装。请勿先卸载或清除应用数据。测试版使用独立包名，存档不会自动迁移。
- Android 可能拒绝降级安装。为避免丢失存档，请勿为了降级而清除数据。

## 开发快照

此标签对应 2026-09-21 保存的 Android 兼容工程，包含 [Android 工程](android/)、[兼容层](src/) 和 [依赖补丁](backup/patches/)。构建还需要单独提供游戏资源，详见[依赖与构建说明](BACKUP.md)。

## 项目与许可

本项目是基于 [touchHLE](https://github.com/touchHLE/touchHLE) 的非官方 Android 适配。touchHLE 自身的源码采用 [MPL 2.0](LICENSE)。上游对二进制文件的许可说明为 [GNU GPL 3.0 或更高版本](https://www.gnu.org/licenses/gpl-3.0.html)，详见[上游说明](README.touchHLE.md#license)。各依赖保留自己的许可证。

仓库提供兼容层与 Android 适配代码，不包含 EA 原游戏的完整源码。原游戏程序、美术、音频及商标等权利归相应权利人所有，不在上述开源许可的授权范围内。
