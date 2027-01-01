# Explicit ABI prevents the NDK toolchain's armeabi-v7a default when invoked
# through cargo/cmake rather than Gradle.
set(ANDROID_ABI arm64-v8a CACHE STRING "" FORCE)
set(ANDROID_PLATFORM android-21 CACHE STRING "" FORCE)
include("$ENV{ANDROID_NDK_HOME}/build/cmake/android.toolchain.cmake")
