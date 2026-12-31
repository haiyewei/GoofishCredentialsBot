pub const WS_URL: &str = "wss://wss-goofish.dingtalk.com/";
pub const HEARTBEAT_INTERVAL_SECS: u64 = 15;
pub const TOKEN_REFRESH_INTERVAL_SECS: u64 = 3600;
pub const MAX_RECONNECT_ATTEMPTS: u32 = 5;
pub const RECONNECT_DELAY_SECS: u64 = 5;

pub const APP_KEY: &str = "444e9908a51d1cb236a27862abc769c9";
pub const SIGN_APP_KEY: &str = "34839810";

pub const API_BASE: &str = "https://h5api.m.goofish.com/h5";
pub const PASSPORT_BASE: &str = "https://passport.goofish.com";

pub const API_TOKEN: &str = "mtop.taobao.idlemessage.pc.login.token";
pub const API_ORDER_DETAIL: &str = "mtop.idle.web.trade.order.detail";
pub const API_CONFIRM_SHIPMENT: &str = "mtop.taobao.idle.logistic.consign.dummy";
pub const API_FREE_SHIPPING: &str = "mtop.idle.groupon.activity.seller.freeshipping";
pub const API_USER_HEAD: &str = "mtop.idle.web.user.page.head";
pub const API_USER_NAV: &str = "mtop.idle.web.user.page.nav";
pub const API_ITEM_LIST: &str = "mtop.idle.web.xyh.item.list";

pub const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36";

pub fn build_api_url(method: &str) -> String {
    format!("{API_BASE}/{method}/1.0/")
}
