# 间谍鼠 · SPYmouse Android

**最新正式版 3.4.0**　[下载 APK（ARM64）](https://github.com/wybs-123/spymouse-android-public/releases/download/v3.4.0/spy-mouse-3.4.0.apk) · [更新说明](https://github.com/wybs-123/spymouse-android-public/releases/tag/v3.4.0) · [SHA-256 校验文件](https://github.com/wybs-123/spymouse-android-public/releases/download/v3.4.0/SHA256SUMS-3.4.0.txt)

基于 [touchHLE](https://github.com/touchHLE/touchHLE) 的非官方 Android 兼容项目，支持离线游玩、中文关卡名和成就预览。后续版本可在[最新发布页](https://github.com/wybs-123/spymouse-android-public/releases/latest)查看。

## 3.4.0 更新内容

- 默认启用高清选关地图、房间、角色和部分界面素材。
- 章节与房间共用 48 MiB 高清解码缓存，减少重复解码。触摸位置、碰撞范围和画面比例保持不变。
- 关卡按正常进度解锁，奶酪按游戏规则消耗。正式版未开启全关卡解锁或无限奶酪。

## 安装与升级

1. 确认设备支持 64 位 ARM（`arm64-v8a`）。建议使用 Android 6.0 及以上系统。Android 5.x 打开关卡预览时可能崩溃，16 KiB 内存页设备兼容性仍待验证。
2. 下载上方的 `spy-mouse-3.4.0.apk`（约 239 MiB）。也可以在发布页的 **Assets** 中选择 APK。`Source code` 压缩包用于查看源码。
3. 从旧正式版升级前请先备份存档，然后直接覆盖安装。**请勿先卸载或清除应用数据。** 测试版使用独立包名，存档不会自动迁移。

| 3.4.0 安装包 | 信息 |
| --- | --- |
| 包名 | `com.ea.spymouse_na` |
| 版本代码 | `30400` |
| APK SHA-256 | `1b22a2723f2087dffaa9b25ce674e1118c60e8b7f171bcf9158977462b884d6b` |

2027 年 1 月 1 日，三个版本的安装包均清理了内嵌资源中的非游戏数据，并用原正式证书重新签名。游戏文件和版本号保持不变。新包的校验值已更新，请以各版本发布页的 `SHA256SUMS` 文件为准。

## 历史版本

| 版本 | 主要变化 |
| --- | --- |
| [3.3.0](https://github.com/wybs-123/spymouse-android-public/releases/tag/v3.3.0) | 局内标出已完成的成就，预览窗口增加关卡名和弹出动画，计时显示到秒。 |
| [3.2.0](https://github.com/wybs-123/spymouse-android-public/releases/tag/v3.2.0) | 补齐 UTF-32 文本解码，关闭地图上的“评价应用”入口，修复相关崩溃。 |

## 源码与构建

`main` 提供 3.4.0 的兼容层和 Android 工程。可以从 [Android 入口](android/app/src/main/java/org/touchhle/android/MainActivity.java)、[关卡预览](android/app/src/main/java/org/touchhle/android/GoalPreview.java)、[成就逻辑](src/spymouse_goals.rs) 和 [高清资源加载](src/world_hd.rs) 开始阅读。

| 正式版 | 适配源码 | 构建后归档日期 |
| --- | --- | --- |
| 3.4.0 | [v3.4.0](https://github.com/wybs-123/spymouse-android-public/tree/v3.4.0) | 2026-12-25 |
| 3.3.0 | [v3.3.0](https://github.com/wybs-123/spymouse-android-public/tree/v3.3.0) | 2026-10-07 |
| 3.2.0 | [v3.2.0](https://github.com/wybs-123/spymouse-android-public/tree/v3.2.0) | 2026-09-21 |

这些标签对应构建后保存的开发快照。编译还需准备依赖、游戏资源及自己的签名材料，尚未验证在全新环境下重建相同的安装包。详见[依赖与构建说明](BACKUP.md)和 [3.4.0 核验记录](backup/releases/3.4.0.md)。

## 项目与许可

本项目是基于 [touchHLE](https://github.com/touchHLE/touchHLE) 的非官方 Android 适配。touchHLE 自身的源码采用 [MPL 2.0](LICENSE)。上游对二进制文件的许可说明为 [GNU GPL 3.0 或更高版本](https://www.gnu.org/licenses/gpl-3.0.html)，详见[上游说明](README.touchHLE.md#license)。各依赖保留自己的许可证。

仓库提供兼容层与 Android 适配代码，不包含 EA 原游戏的完整源码。原游戏程序、美术、音频及商标等权利归相应权利人所有，不在上述开源许可的授权范围内。
