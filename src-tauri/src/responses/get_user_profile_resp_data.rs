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
    #[serde(default, deserialize_with = "deserialize_fname")]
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

fn deserialize_fname<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    Ok(Option::<String>::deserialize(d)?.unwrap_or_default())
}

#[cfg(test)]
mod profile_tests {
    use super::GetUserProfileRespData as Profile;
    use serde_json::{from_value, json};

    #[test]
    fn profile_fname_compatibility() {
        let mut data = json!({
            "uid":"42","username":"test","email":"test@example.org","emailverified":"yes",
            "photo":"test.jpg","gender":"Male","message":null,"coin":"5","album_favorites":1,
            "s":"dummy","level_name":"test","level":1,"nextLevelExp":100,"exp":"5",
            "expPercent":5.0,"badges":[],"album_favorites_max":100,"ad_free":false,
            "charge":"1/30","jar":"0/1","invitation_qrcode":"","invitation_url":"","invited_cnt":"0"
        });
        let parsed = from_value::<Profile>(data.clone()).unwrap();
        assert_eq!(parsed.fname, "");
        assert_eq!(parsed.coin, 5);
        data["fname"] = json!(null);
        assert_eq!(from_value::<Profile>(data.clone()).unwrap().fname, "");
        data["fname"] = json!("Alice");
        assert_eq!(from_value::<Profile>(data.clone()).unwrap().fname, "Alice");
        data["fname"] = json!(123);
        assert!(from_value::<Profile>(data.clone()).is_err());
        data.as_object_mut().unwrap().remove("fname");
        data.as_object_mut().unwrap().remove("uid");
        assert!(from_value::<Profile>(data).is_err());
    }
}
