# Sourced by the other scripts: everything is kept inside this folder, nothing is installed on the system.
DEV=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
export RUSTUP_HOME=$DEV/rustup CARGO_HOME=$DEV/cargo PATH=$DEV/cargo/bin:$PATH
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=$DEV/ztools/hostcc CC_x86_64_unknown_linux_gnu=$DEV/ztools/hostcc
export SDKROOT=$DEV/emptysdk IPHONEOS_DEPLOYMENT_TARGET=17.0 CC_aarch64_apple_ios=$DEV/ztools/cc AR_aarch64_apple_ios=$DEV/ztools/ar CARGO_TARGET_AARCH64_APPLE_IOS_LINKER=$DEV/ztools/skiplink
