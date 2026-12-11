//! 品牌中央常量 —— Sprint 1 品牌替换的唯一入口。
//!
//! 所有产品名、显示名、User-Agent、数据目录名等品牌字符串集中在此。
//! 换品牌只需改本文件 + logo 资源，其余代码引用 `BRAND` 常量。
//!
//! 当前状态：Sprint 1 占位（品牌候选待 BOSS 拍板后替换）。

/// 品牌候选（Sprint 1 产出，待拍板）
///   - **Cascade**：瀑布/流意象，下载=数据倾泻，云同步=跨设备级联；7 字母，国际化干净
///   - **FetchNest**：fetch（下载）+ nest（巢/云home），温暖安全感
///   - **DropCore**：drop（下载）+ core（引擎/核心），技术感强
///
/// 当前占位品牌名（拍板前用，正式发布前必须替换）
pub const BRAND_NAME: &str = "Cascade";

/// 品牌全名（展示用）
pub const BRAND_DISPLAY: &str = "Cascade";

/// User-Agent 前缀（引擎 HTTP 请求用）
pub const BRAND_USER_AGENT: &str = "Cascade";

/// 数据目录名（%APPDATA%/Cascade 等）
pub const BRAND_DATA_DIR: &str = "Cascade";

/// Windows 注册表/开始菜单显示名
pub const BRAND_APP_NAME: &str = "Cascade";

/// 公司名（Windows 版本信息）
pub const BRAND_COMPANY: &str = "Cascade";

/// 产品名（Windows 版本信息）
pub const BRAND_PRODUCT: &str = "Cascade";

/// Link 协议 app 标识（局域网设备发现用）
pub const BRAND_LINK_APP: &str = "Cascade";

/// 通知分组名
pub const BRAND_NOTIFY_GROUP: &str = "Cascade";

/// app 版本（CI 注入 FLUXDOWN_APP_VERSION，本地回退）
pub const APP_VERSION: &str = match option_env!("FLUXDOWN_APP_VERSION") {
    Some(v) => v,
    None => env!("CARGO_PKG_VERSION"),
};
