# SPYmouse 3.3.0 适配源码与依赖

这个开发快照归档于 2026-10-07。Android 配置中的正式版为 `3.3.0`，版本代码为 `30300`。快照记录了构建后的项目状态，未在全新机器上完整重建。只想安装游戏时，可前往 [Releases](https://github.com/wybs-123/spymouse-android-public/releases/tag/v3.3.0)。

## 阅读工程

- [src/](src/) 包含基于 touchHLE 的运行时、系统框架适配和游戏兼容改动。
- [android/app/](android/app/) 包含 Android 入口、界面、应用清单、JNI 和 Gradle 配置。
- [.tools/](.tools/) 包含开发、资源准备和测试脚本。其中的本机路径、历史版本号及旧包摘要需要按环境核对。当前公开 APK 的摘要以发布页为准。
- [README.touchHLE.md](README.touchHLE.md) 保留了对应上游工程的说明。依赖版本由子模块提交和 Cargo.lock 记录。

## 取出指定版本的代码

在安装 Git 后运行以下命令。每次请使用新的工作目录。

```sh
git clone --branch v3.3.0 --recurse-submodules https://github.com/wybs-123/spymouse-android-public.git spymouse-3.3.0
cd spymouse-3.3.0
git -C vendor/SDL apply --check ../../backup/patches/SDL.patch
git -C vendor/openal-soft apply --check ../../backup/patches/openal-soft.patch
git -C vendor/SDL apply ../../backup/patches/SDL.patch
git -C vendor/openal-soft apply ../../backup/patches/openal-soft.patch
```

两份补丁针对该标签记录的依赖提交。请先确认检查通过，避免重复应用或覆盖本地依赖改动。

## 构建所需的其他输入

请参考 [Android 构建配置](android/app/build.gradle.kts) 和 [上游说明](README.touchHLE.md) 准备 Rust、JDK、Android SDK、NDK 及 Gradle 环境。正式版配置使用 `spyMouseRelease`。测试参数和开发签名仅用于本地调试。

Git 仓库未收录完整的游戏程序包、派生资源、原生构建输出、专用图像、图标和字体、玩家数据或签名材料。构建时需要自行准备有权使用的资源，并使用自己的密钥。不同签名生成的安装包无法直接覆盖同包名的现有正式版。

公开版重新封装了内嵌资源，保留应用目录中的程序和数据，去掉与游戏无关的外围文件，随后更新资源摘要并使用原证书重新签名。完整核验范围和已知限制见[本版发布说明](https://github.com/wybs-123/spymouse-android-public/releases/tag/v3.3.0)。
