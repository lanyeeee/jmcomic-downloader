use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
};

use eyre::{OptionExt, WrapErr};
use tauri::{AppHandle, Manager};
use tracing::instrument;
use walkdir::WalkDir;

use crate::{
    extensions::{AppHandleExt, WalkDirEntryExt},
    types::Comic,
};

/// 本地库存的索引目录，存放每本漫画元数据的副本。
/// 下载目录里的文件被移走后，靠这里的副本仍能列出库存。
pub fn get_library_index_dir(app: &AppHandle) -> eyre::Result<PathBuf> {
    let index_dir = app.path().app_data_dir()?.join("library");
    std::fs::create_dir_all(&index_dir)
        .wrap_err(format!("创建索引目录`{}`失败", index_dir.display()))?;
    Ok(index_dir)
}

/// 从索引目录里读出"磁盘上已经不存在"的漫画条目，并把它们标记为本地缺失
pub fn load_comics_only_in_index(index_dir: &Path, existing_ids: &HashSet<i64>) -> Vec<Comic> {
    let mut comics = Vec::new();

    let Ok(entries) = std::fs::read_dir(index_dir) else {
        return comics;
    };

    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
            continue;
        }

        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };

        let Ok(mut comic) = serde_json::from_str::<Comic>(&text) else {
            tracing::error!("解析索引条目`{}`失败，已跳过", path.display());
            continue;
        };

        if existing_ids.contains(&comic.id) {
            continue;
        }

        comic.mark_as_missing();
        comics.push(comic);
    }

    comics
}

pub fn filename_filter(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '\\' | '/' | '\n' => ' ',
            ':' => '：',
            '*' => '⭐',
            '?' => '？',
            '"' => '\'',
            '<' => '《',
            '>' => '》',
            '|' => '丨',
            _ => c,
        })
        .collect::<String>()
        .trim()
        .trim_end_matches('.')
        .trim()
        .to_string()
}

// 计算MD5哈希并返回十六进制字符串
pub fn md5_hex(data: &str) -> String {
    format!("{:x}", md5::compute(data))
}

#[instrument(level = "error", skip_all)]
pub fn create_id_to_dir_map(app: &AppHandle) -> eyre::Result<HashMap<i64, PathBuf>> {
    let mut id_to_dir_map: HashMap<i64, PathBuf> = HashMap::new();
    let download_dir = app.get_config().read().download_dir.clone();
    if !download_dir.exists() {
        return Ok(id_to_dir_map);
    }

    for entry in WalkDir::new(&download_dir)
        .into_iter()
        .filter_map(Result::ok)
    {
        let path = entry.path();
        if !entry.is_comic_metadata() {
            continue;
        }

        let metadata_str =
            std::fs::read_to_string(path).wrap_err(format!("读取`{}`失败", path.display()))?;
        let comic_json: serde_json::Value = serde_json::from_str(&metadata_str).wrap_err(
            format!("将`{}`反序列化为serde_json::Value失败", path.display()),
        )?;
        let id = comic_json
            .get("id")
            .and_then(serde_json::Value::as_i64)
            .ok_or_eyre(format!("`{}`没有`id`字段", path.display()))?;

        let parent = path
            .parent()
            .ok_or_eyre(format!("`{}`没有父目录", path.display()))?;

        id_to_dir_map.entry(id).or_insert(parent.to_path_buf());
    }
    Ok(id_to_dir_map)
}

#[instrument(level = "error", skip_all, fields(aid = aid))]
pub async fn get_comic(app: AppHandle, aid: i64) -> eyre::Result<Comic> {
    let jm_client = app.get_jm_client();

    let comic_resp_data = jm_client.get_comic(aid).await?;

    let comic = Comic::from_comic_resp_data(&app, comic_resp_data)?;

    Ok(comic)
}

#[cfg(test)]
mod tests {
    use super::load_comics_only_in_index;
    use crate::types::Comic;
    use std::collections::HashSet;
    use std::path::PathBuf;

    fn temp_index_dir(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default();
        let dir = std::env::temp_dir().join(format!("jmcomic-index-{tag}-{nanos}"));
        std::fs::create_dir_all(&dir).expect("创建临时目录失败");
        dir
    }

    #[test]
    fn reads_comics_that_only_exist_in_index() {
        let dir = temp_index_dir("only");
        let comic = Comic {
            id: 123_456,
            name: "索引里的漫画".to_owned(),
            ..Comic::default()
        };
        std::fs::write(
            dir.join("123456.json"),
            serde_json::to_string(&comic).expect("序列化失败"),
        )
        .expect("写入索引失败");

        let comics = load_comics_only_in_index(&dir, &HashSet::new());

        assert_eq!(comics.len(), 1);
        assert_eq!(comics[0].name, "索引里的漫画");
        assert_eq!(comics[0].local_state, Some(crate::types::LocalState::Missing));
        assert!(comics[0].comic_download_dir.is_none());
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn skips_comics_still_on_disk() {
        let dir = temp_index_dir("skip");
        let comic = Comic {
            id: 654_321,
            ..Comic::default()
        };
        std::fs::write(
            dir.join("654321.json"),
            serde_json::to_string(&comic).expect("序列化失败"),
        )
        .expect("写入索引失败");

        let existing: HashSet<i64> = [654_321].into_iter().collect();
        let comics = load_comics_only_in_index(&dir, &existing);

        assert!(comics.is_empty());
        std::fs::remove_dir_all(dir).ok();
    }
}

