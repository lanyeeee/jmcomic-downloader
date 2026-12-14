use serde::{Deserialize, Serialize};
use specta::Type;

use super::string_to_i64;

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct GetUserProfileRespData {
    pub uid: String,
    pub username: String,
    pub email: String,
    pub emailverified: String,
    pub photo: String,
    /// 服务端登录响应已不再返回该字段（仅资料接口可能带），缺失时按空串处理
    #[serde(default)]
    pub fname: String,
    pub gender: String,
    pub message: Option<String>,
    #[serde(deserialize_with = "string_to_i64")]
    pub coin: i64,
    #[serde(rename = "album_favorites")]
    pub album_favorites: i64,
    pub s: String,
    #[serde(rename = "level_name")]
    pub level_name: String,
    pub level: i64,
    pub next_level_exp: i64,
    pub exp: String,
    pub exp_percent: f64,
    #[serde(rename = "album_favorites_max")]
    pub album_favorites_max: i64,
    #[serde(rename = "ad_free")]
    pub ad_free: bool,
    pub charge: String,
    pub jar: String,
    #[serde(rename = "invitation_qrcode")]
    pub invitation_qrcode: String,
    #[serde(rename = "invitation_url")]
    pub invitation_url: String,
    #[serde(rename = "invited_cnt")]
    pub invited_cnt: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-12 线上登录响应不再包含 fname，解析不能再因此失败
    #[test]
    fn missing_fname_falls_back_to_empty() {
        let json = r#"{"uid":"24261763","username":"u","email":"e@example.com","emailverified":"yes","photo":"nopic-Male.gif?v=0","gender":"Male","message":null,"coin":"20","album_favorites":0,"s":"","level_name":"士兵","level":0,"nextLevelExp":0,"exp":"0","expPercent":0.0,"album_favorites_max":100,"ad_free":false,"charge":"0","jar":"0","invitation_qrcode":"","invitation_url":"","invited_cnt":"0"}"#;
        let data: GetUserProfileRespData = serde_json::from_str(json).expect("缺少 fname 时应能解析");
        assert_eq!(data.fname, "");
        assert_eq!(data.uid, "24261763");
        assert_eq!(data.coin, 20);
    }
}
