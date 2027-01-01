# SPYmouse 3.3.0 正式版

这是历史版本。需要高清地图、角色和房间的玩家可前往[最新发布页](https://github.com/wybs-123/spymouse-android-public/releases/latest)。

[下载 3.3.0 APK](https://github.com/wybs-123/spymouse-android-public/releases/download/v3.3.0/spy-mouse-3.3.0.apk) · [SHA-256 校验文件](https://github.com/wybs-123/spymouse-android-public/releases/download/v3.3.0/SHA256SUMS-3.3.0.txt)

## 更新内容

- 局内读取该关卡的历史成就，已获得的成就以橙红色和完成标识显示。重新开始本局后仍可见。
- 关卡预览顶部显示关卡名称，宽度和高度调整为此前的 80%，增加弹性出现动画。保留独立返回按钮和 Boss 关卡布局。
- 局内计时显示到秒。成就判定和结算计时精度保持不变。成就栏仍使用原版图标，随游戏界面一起收起。
- 保留正常关卡进度、隐藏关出口解锁和奶酪消耗规则。

## 安装与升级

- 适用于支持 `arm64-v8a` 的 Android 设备，建议使用 Android 6.0 及以上系统。
- 从较早的正式版升级时请先备份存档，然后覆盖安装。请勿先卸载或清除应用数据。测试版使用独立包名，存档不会自动迁移。
- Android 可能拒绝降级安装。为避免丢失存档，请勿为了降级而清除数据。

## 开发快照

此标签对应 2026-10-07 保存的 Android 兼容工程，包含 [Android 工程](android/)、[兼容层](src/) 和 [依赖补丁](backup/patches/)。构建还需要单独提供游戏资源，详见[依赖与构建说明](BACKUP.md)。

## 项目与许可

本项目是基于 [touchHLE](https://github.com/touchHLE/touchHLE) 的非官方 Android 适配。touchHLE 自身的源码采用 [MPL 2.0](LICENSE)。上游对二进制文件的许可说明为 [GNU GPL 3.0 或更高版本](https://www.gnu.org/licenses/gpl-3.0.html)，详见[上游说明](README.touchHLE.md#license)。各依赖保留自己的许可证。

仓库提供兼容层与 Android 适配代码，不包含 EA 原游戏的完整源码。原游戏程序、美术、音频及商标等权利归相应权利人所有，不在上述开源许可的授权范围内。
