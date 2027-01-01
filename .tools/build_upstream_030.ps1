$ErrorActionPreference = 'Stop'
$env:PATH = "$HOME/.cargo/bin;C:/Android/Sdk/cmake/3.22.1/bin;" + $env:PATH
$env:CARGO_HOME = 'C:/Users/Public/SpyMouseReverseTools/cargo-home-real'
$env:CARGO_TARGET_DIR = 'C:/Users/Public/SpyMouseReverseTools/build-target'
$env:ANDROID_NDK_HOME = 'C:/Android/Sdk/ndk/25.2.9519653'
$env:ANDROID_NDK_ROOT = $env:ANDROID_NDK_HOME
$env:CMAKE_GENERATOR = 'Ninja'
$env:CMAKE_TOOLCHAIN_FILE = 'T:/.tools/android-arm64-toolchain.cmake'
$env:CC_aarch64_linux_android = "$env:ANDROID_NDK_HOME/toolchains/llvm/prebuilt/windows-x86_64/bin/aarch64-linux-android21-clang.cmd"
$env:CXX_aarch64_linux_android = "$env:ANDROID_NDK_HOME/toolchains/llvm/prebuilt/windows-x86_64/bin/aarch64-linux-android21-clang++.cmd"
Set-Location T:/
cargo ndk -t arm64-v8a -P 21 build --offline --release --lib --no-default-features --features touchHLE_openal_soft_wrapper/static,sdl2/bundled
exit $LASTEXITCODE
