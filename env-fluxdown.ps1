# FluxDown spike 环境启动脚本 —— 在本机跑 cargo 前的固定动作
# 用法: 在 fluxdown-spike 目录下 .\env-fluxdown.ps1
# 背景: 本机沙箱里 cargo 的 HTTPS (schannel) 不可用、MSYS2 perl 崩溃、无 MSVC Build Tools，
#       这套环境是唯一验证过的组合。缺一步都会卡住。

$ErrorActionPreference = 'Stop'

# 1) 本地 crates 镜像（node mirror-server.js 8099 必须先在别的窗口跑着）
$env:CARGO_HOME       = "$PSScriptRoot\cargo-home"
$env:NO_PROXY         = '127.0.0.1,localhost'
$env:CARGO_NET_GIT_FETCH_WITH_CLI = 'true'

# 2) OpenSSL（dlltool 导入库 + crate 头文件拼装，版本 3.6.3）
$env:OPENSSL_DIR     = "$PSScriptRoot\openssl"
$env:OPENSSL_LIB_DIR = "$PSScriptRoot\openssl\lib"
$env:OPENSSL_INCLUDE_DIR = "$PSScriptRoot\openssl\include"
$env:OPENSSL_NO_VENDOR = '1'   # 依赖链默认 vendored，必须显式关掉才认 OPENSSL_DIR

# 3) MinGW gcc/ld（默认 rustup 工具链是 windows-gnu，需要它做链接器）
#    + Git ucrt64 bin（运行时解析 OpenSSL DLL）
$env:PATH = "D:\_tools\mingwroot\mingw64\bin;D:\Program Files\Git\ucrt64\bin;$env:PATH"

Write-Host "fluxdown-spike env ready. mirror must be running on :8099."
