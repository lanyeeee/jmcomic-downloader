use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
};

use eyre::{eyre, OptionExt, WrapErr};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::AppHandle;
use tracing::instrument;
use walkdir::WalkDir;

use crate::{
    extensions::{AppHandleExt, WalkDirEntryExt},
    responses::{GetComicRespData, RelatedListRespData},
    utils,
};

use super::{ChapterInfo, DirFmtParams};

/// 章节目录里是否还能找到至少一张图片；找到第一张就返回，避免整目录遍历
fn chapter_dir_has_images(dir: &Path) -> bool {
    use crate::extensions::PathIsImg;

    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };

    entries
        .filter_map(Result::ok)
        .any(|entry| entry.path().is_common_img())
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
#[allow(clippy::struct_field_names)]
pub struct Comic {
    pub id: i64,
    pub name: String,
    pub addtime: String,
    pub description: String,
    #[serde(rename = "total_views")]
    pub total_views: String,
    pub likes: String,
    pub chapter_infos: Vec<ChapterInfo>,
    #[serde(rename = "series_id")]
    pub series_id: String,
    #[serde(rename = "comment_total")]
    pub comment_total: String,
    pub author: Vec<String>,
    pub tags: Vec<String>,
    pub works: Vec<String>,
    pub actors: Vec<String>,
    #[serde(rename = "related_list")]
    pub related_list: Vec<RelatedListRespData>,
    pub liked: bool,
    #[serde(rename = "is_favorite")]
    pub is_favorite: bool,
    #[serde(rename = "is_aids")]
    pub is_aids: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_downloaded: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comic_download_dir: Option<PathBuf>,
    /// 导出状态，只在从本地库存读取（`from_metadata`）时计算，不写入元数据文件
    #[serde(skip_serializing_if = "Option::is_none")]
    pub export_status: Option<ExportStatus>,
    /// 漫画种类（按标签推断），只在从本地库存读取时计算，不写入元数据文件
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<ComicRegion>,
    /// 本地文件状态：文件是否真的还在磁盘上
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_state: Option<LocalState>,
    /// 元数据还在、但章节目录里已经没有图片的章节数
    #[serde(skip_serializing_if = "Option::is_none")]
    pub missing_chapters: Option<i64>,
}

/// 漫画在本地磁盘上的实际状态
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum LocalState {
    /// 已下载的章节都还有图片
    #[default]
    Present,
    /// 部分章节的图片已经不在了
    Partial,
    /// 整本都不在本地了（可能只剩索引）
    Missing,
}

/// 漫画种类分区，按标签推断
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ComicRegion {
    Japanese,
    Korean,
    American,
    #[default]
    Other,
}

impl ComicRegion {
    /// 判定用的关键词，命中顺序即优先级：韩漫 > 日漫 > 美漫 > 其他
    const KOREAN_KEYWORDS: [&'static str; 5] = ["韓漫", "韩漫", "條漫", "条漫", "webtoon"];
    const JAPANESE_KEYWORDS: [&'static str; 3] = ["日漫", "manga", "japanese"];
    const AMERICAN_KEYWORDS: [&'static str; 3] = ["美漫", "western", "american"];

    fn texts_contain(texts: &[&str], keywords: &[&str]) -> bool {
        texts.iter().any(|text| {
            let text = text.to_lowercase();
            keywords.iter().any(|keyword| text.contains(keyword))
        })
    }

    fn tags_contain(tags: &[String], keywords: &[&str]) -> bool {
        let tag_refs: Vec<&str> = tags.iter().map(String::as_str).collect();
        Self::texts_contain(&tag_refs, keywords)
    }

    /// 标题/作者里是否含假名（平假名或片假名），用来兜底识别没有打`日漫`标签的日系作品
    fn contains_kana(texts: &[&str]) -> bool {
        texts.iter().any(|text| {
            text.chars().any(|ch| {
                matches!(ch, '\u{3041}'..='\u{3096}' | '\u{30A1}'..='\u{30FA}')
            })
        })
    }

    /// 标题/作者里是否含谚文，用来兜底识别没有打`韓漫`标签的韩系作品
    fn contains_hangul(texts: &[&str]) -> bool {
        texts
            .iter()
            .any(|text| text.chars().any(|ch| matches!(ch, '\u{AC00}'..='\u{D7A3}')))
    }

    /// 推断漫画种类：先看标签，标签没写就用标题/作者的假名、谚文兜底
    pub fn detect(tags: &[String], name: &str, authors: &[String]) -> Self {
        let mut texts: Vec<&str> = vec![name];
        texts.extend(authors.iter().map(String::as_str));
        let tag_refs: Vec<&str> = tags.iter().map(String::as_str).collect();
        let all_texts: Vec<&str> = texts.iter().copied().chain(tag_refs).collect();

        if Self::tags_contain(tags, &Self::KOREAN_KEYWORDS) || Self::contains_hangul(&texts) {
            return Self::Korean;
        }
        if Self::tags_contain(tags, &Self::JAPANESE_KEYWORDS) || Self::contains_kana(&texts) {
            return Self::Japanese;
        }
        if Self::tags_contain(tags, &Self::AMERICAN_KEYWORDS) || Self::texts_contain(&all_texts, &Self::AMERICAN_KEYWORDS) {
            return Self::American;
        }
        Self::Other
    }
}

/// 本地库存里一本漫画的导出情况统计
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ExportStatus {
    /// 统计口径下的章节总数，即已下载的章节数
    pub downloaded_chapters: i64,
    /// 其中已导出过 PDF 的章节数
    pub pdf_exported_chapters: i64,
    /// 其中已导出过 CBZ 的章节数
    pub cbz_exported_chapters: i64,
}

impl Comic {
    #[instrument(
        level = "error",
        skip_all,
        fields(comic_id = comic.id, comic_title = comic.name)
    )]
    pub fn from_comic_resp_data(app: &AppHandle, comic: GetComicRespData) -> eyre::Result<Comic> {
        let mut chapter_infos: Vec<ChapterInfo> = comic
            .series
            .into_iter()
            .enumerate()
            .filter_map(|(index, s)| {
                let chapter_id = s.id.parse().ok()?;
                #[allow(clippy::cast_possible_wrap)]
                let order = (index + 1) as i64;
                let mut chapter_title = format!("第{order}话");
                if !s.name.is_empty() {
                    #[allow(clippy::format_push_string)]
                    chapter_title.push_str(&format!(" {}", &s.name));
                }
                let chapter_info = ChapterInfo {
                    chapter_id,
                    chapter_title,
                    order,
                    is_pdf_exported: false,
                    is_cbz_exported: false,
                    img_count: None,
                    is_downloaded: None,
                    chapter_download_dir: None,
                };
                Some(chapter_info)
            })
            .collect();
        // 如果没有章节信息，就添加一个默认的章节信息
        if chapter_infos.is_empty() {
            chapter_infos.push(ChapterInfo {
                chapter_id: comic.id,
                chapter_title: "第1话".to_owned(),
                order: 1,
                is_pdf_exported: false,
                is_cbz_exported: false,
                img_count: None,
                is_downloaded: None,
                chapter_download_dir: None,
            });
        }

        let mut comic = Comic {
            id: comic.id,
            name: comic.name,
            addtime: comic.addtime,
            description: comic.description,
            total_views: comic.total_views,
            likes: comic.likes,
            chapter_infos,
            series_id: comic.series_id,
            comment_total: comic.comment_total,
            author: comic.author,
            tags: comic.tags,
            works: comic.works,
            actors: comic.actors,
            related_list: comic.related_list,
            liked: comic.liked,
            is_favorite: comic.is_favorite,
            is_aids: comic.is_aids,
            is_downloaded: None,
            comic_download_dir: None,
            export_status: None,
            region: None,
            local_state: None,
            missing_chapters: None,
        };

        let id_to_dir_map = utils::create_id_to_dir_map(app)?;

        // TODO: 这是为了兼容v0.15.4及之前的版本，后续需要移除，计划在v0.17.0之后移除
        if let Some(comic_download_dir) = id_to_dir_map.get(&comic.id) {
            comic
                .create_chapter_metadata_for_old_version(comic_download_dir)
                .wrap_err("为旧版本创建章节元数据失败")?;
        }

        comic.update_fields(&id_to_dir_map)?;

        Ok(comic)
    }

    #[instrument(level = "error", skip_all, fields(comic_id = self.id, comic_title = self.name))]
    pub fn update_fields(&mut self, id_to_dir_map: &HashMap<i64, PathBuf>) -> eyre::Result<()> {
        if let Some(comic_download_dir) = id_to_dir_map.get(&self.id) {
            self.comic_download_dir = Some(comic_download_dir.clone());
            self.is_downloaded = Some(true);

            self.update_chapter_infos_fields()
                .wrap_err("更新章节信息字段失败")?;
        }

        Ok(())
    }

    #[instrument(level = "error", skip_all, fields(metadata_path = %metadata_path.display()))]
    pub fn from_metadata(metadata_path: &Path) -> eyre::Result<Comic> {
        let comic_json = std::fs::read_to_string(metadata_path)?;
        let mut comic = serde_json::from_str::<Comic>(&comic_json)
            .wrap_err("将元数据文件反序列化为Comic失败")?;
        // 来自元数据的章节信息没有`download_dir`和`is_downloaded`字段，需要更新
        let parent = metadata_path
            .parent()
            .ok_or_eyre(format!("`{}`没有父目录", metadata_path.display()))?;
        let comic_download_dir = parent.to_path_buf();

        // TODO: 这是为了兼容v0.15.4及之前的版本，后续需要移除，计划在v0.17.0之后移除
        comic
            .create_chapter_metadata_for_old_version(&comic_download_dir)
            .wrap_err("为旧版本创建章节元数据失败")?;

        comic.comic_download_dir = Some(comic_download_dir);
        comic.is_downloaded = Some(true);

        comic.update_chapter_infos_fields()?;

        comic.refresh_export_status();
        comic.refresh_region();
        comic.refresh_local_state();

        Ok(comic)
    }

    /// 根据章节目录里的元数据统计导出状态。
    /// 分母是已下载的章节；如果没有任何章节被标记为已下载（例如旧版本目录），
    /// 就退化为用全部章节做分母，避免统计结果恒为 0。
    pub fn refresh_export_status(&mut self) {
        let downloaded_chapters: Vec<&ChapterInfo> = self
            .chapter_infos
            .iter()
            .filter(|chapter_info| chapter_info.is_downloaded == Some(true))
            .collect();

        let chapters: Vec<&ChapterInfo> = if downloaded_chapters.is_empty() {
            self.chapter_infos.iter().collect()
        } else {
            downloaded_chapters
        };

        let count_to_i64 = |count: usize| i64::try_from(count).unwrap_or(i64::MAX);

        let downloaded_chapters = count_to_i64(chapters.len());
        let pdf_exported_chapters = count_to_i64(
            chapters
                .iter()
                .filter(|chapter_info| chapter_info.is_pdf_exported)
                .count(),
        );
        let cbz_exported_chapters = count_to_i64(
            chapters
                .iter()
                .filter(|chapter_info| chapter_info.is_cbz_exported)
                .count(),
        );

        self.export_status = Some(ExportStatus {
            downloaded_chapters,
            pdf_exported_chapters,
            cbz_exported_chapters,
        });
    }

    /// 根据标签推断漫画种类，用于本地库存的分区展示
    pub fn refresh_region(&mut self) {
        self.region = Some(ComicRegion::detect(&self.tags, &self.name, &self.author));
    }

    /// 检查"元数据说已下载"的章节，图片是否真的还在磁盘上。
    /// 用户可能为了腾空间把图片搬走、只留下元数据，这里用来识别这种空壳。
    pub fn refresh_local_state(&mut self) {
        let mut downloaded_chapters = 0_i64;
        let mut missing_chapters = 0_i64;

        for chapter_info in &self.chapter_infos {
            if chapter_info.is_downloaded != Some(true) {
                continue;
            }
            downloaded_chapters += 1;

            // 元数据里记着 0 张图，说明原站这一章本来就是空的，不算缺失
            if chapter_info.img_count == Some(0) {
                continue;
            }

            let has_images = chapter_info
                .chapter_download_dir
                .as_ref()
                .is_some_and(|dir| chapter_dir_has_images(dir));

            if !has_images {
                missing_chapters += 1;
            }
        }

        self.local_state = Some(if downloaded_chapters == 0 || missing_chapters >= downloaded_chapters {
            LocalState::Missing
        } else if missing_chapters > 0 {
            LocalState::Partial
        } else {
            LocalState::Present
        });
        self.missing_chapters = Some(missing_chapters);
    }

    /// 标记整本都不在本地了（用于只有索引、磁盘上没有的条目）
    pub fn mark_as_missing(&mut self) {
        self.is_downloaded = None;
        self.comic_download_dir = None;
        for chapter_info in &mut self.chapter_infos {
            chapter_info.is_downloaded = None;
            chapter_info.chapter_download_dir = None;
        }
        self.local_state = Some(LocalState::Missing);
        self.missing_chapters = None;
    }

    #[instrument(level = "error", skip_all, fields(comic_id = self.id, comic_title = self.name))]
    pub fn get_comic_download_dir_name(&self) -> eyre::Result<String> {
        let comic_download_dir = self
            .comic_download_dir
            .as_ref()
            .ok_or_eyre("`comic_download_dir`字段为`None`")?;

        let comic_download_dir_name = comic_download_dir
            .file_name()
            .ok_or_eyre(format!(
                "获取`{}`的目录名失败",
                comic_download_dir.display()
            ))?
            .to_string_lossy()
            .to_string();

        Ok(comic_download_dir_name)
    }

    #[instrument(level = "error", skip_all, fields(comic_id = self.id, comic_title = self.name))]
    pub fn get_comic_export_dir(&self, app: &AppHandle) -> eyre::Result<PathBuf> {
        let (download_dir, export_dir) = {
            let config = app.get_config();
            let config = config.read();
            (config.download_dir.clone(), config.export_dir.clone())
        };

        let Some(comic_download_dir) = self.comic_download_dir.clone() else {
            return Err(eyre!("`comic_download_dir`字段为`None`"));
        };

        // 用户可能改过下载目录，导致老漫画的目录不在当前 download_dir 之下，
        // 这时 strip_prefix 必然失败。导出不该因此直接中断，
        // 退而只用漫画目录名，导出到 export_dir/<漫画目录名>。
        let relative_dir = match comic_download_dir.strip_prefix(&download_dir) {
            Ok(relative) => relative.to_path_buf(),
            Err(_) => {
                let name = comic_download_dir
                    .file_name()
                    .ok_or_eyre(format!(
                        "获取`{}`的目录名失败",
                        comic_download_dir.display()
                    ))?
                    .to_string_lossy()
                    .to_string();
                PathBuf::from(name)
            }
        };

        let comic_export_dir = export_dir.join(&relative_dir);
        Ok(comic_export_dir)
    }

    #[instrument(level = "error", skip_all, fields(comic_id = self.id, comic_title = self.name))]
    pub fn ensure_download_dir_fields(&mut self, app: &AppHandle) -> eyre::Result<()> {
        if self.has_download_dir_fields() {
            return Ok(());
        }

        self.update_download_dir_fields_by_fmt(app)
    }

    pub fn has_download_dir_fields(&self) -> bool {
        let comic_download_dir_ready = self.comic_download_dir.is_some();
        let chapter_download_dir_ready = self
            .chapter_infos
            .iter()
            .all(|chapter| chapter.chapter_download_dir.is_some());

        comic_download_dir_ready && chapter_download_dir_ready
    }

    #[instrument(level = "error", skip_all, fields(comic_id = self.id, comic_title = self.name))]
    pub fn save_comic_metadata(&self) -> eyre::Result<()> {
        let mut comic = self.clone();
        // 将漫画的is_downloaded和comic_download_dir字段设置为None
        // 这样能使这些字段在序列化时被忽略
        comic.is_downloaded = None;
        comic.comic_download_dir = None;
        // 导出状态和种类都是运行时派生出来的，不写入元数据文件
        comic.export_status = None;
        comic.region = None;
        comic.local_state = None;
        comic.missing_chapters = None;
        for chapter in &mut comic.chapter_infos {
            // 将章节的is_downloaded和chapter_download_dir字段设置为None
            // 这样能使这些字段在序列化时被忽略
            chapter.is_downloaded = None;
            chapter.chapter_download_dir = None;
        }

        let comic_download_dir = self
            .comic_download_dir
            .as_ref()
            .ok_or_eyre("`comic_download_dir`字段为`None`")?;
        let metadata_path = comic_download_dir.join("元数据.json");

        std::fs::create_dir_all(comic_download_dir)
            .wrap_err(format!("创建目录`{}`失败", comic_download_dir.display()))?;

        let comic_json =
            serde_json::to_string_pretty(&comic).wrap_err("将Comic序列化为json失败")?;

        std::fs::write(&metadata_path, comic_json)
            .wrap_err(format!("写入文件`{}`失败", metadata_path.display()))?;

        Ok(())
    }

    #[instrument(level = "error", skip_all, fields(comic_id = self.id, comic_title = self.name))]
    pub fn get_cover_path(&self) -> eyre::Result<PathBuf> {
        let comic_download_dir = self
            .comic_download_dir
            .as_ref()
            .ok_or_eyre("`comic_download_dir`字段为`None`")?;

        let cover_path = comic_download_dir.join("cover.jpg");

        Ok(cover_path)
    }

    #[instrument(level = "error", skip_all, fields(comic_id = self.id, comic_title = self.name))]
    pub fn update_download_dir_fields_by_fmt(&mut self, app: &AppHandle) -> eyre::Result<()> {
        if self.chapter_infos.is_empty() {
            return Err(eyre!("没有章节信息，无法更新下载目录字段"));
        }

        let author = self.author.join(", ");
        let mut first_chapter_download_dir = None;

        for chapter_info in &mut self.chapter_infos {
            let chapter_title = &chapter_info.chapter_title;

            let dir_fmt_params = DirFmtParams {
                comic_id: self.id,
                comic_title: self.name.clone(),
                author: author.clone(),
                chapter_id: chapter_info.chapter_id,
                chapter_title: chapter_info.chapter_title.clone(),
                order: chapter_info.order,
            };

            let chapter_download_dir =
                ChapterInfo::get_chapter_download_dir_by_fmt(app, &dir_fmt_params)
                    .wrap_err(format!("章节`{chapter_title}`根据fmt获取章节下载目录失败"))?;

            if first_chapter_download_dir.is_none() {
                first_chapter_download_dir = Some(chapter_download_dir.clone());
            }

            chapter_info.chapter_download_dir = Some(chapter_download_dir);
        }

        let Some(first_chapter_download_dir) = first_chapter_download_dir else {
            return Err(eyre!(
                "处理完所有章节后first_chapter_download_dir仍然为None"
            ));
        };

        let comic_download_dir = first_chapter_download_dir.parent().ok_or_eyre(format!(
            "第一个章节下载目录`{}`没有父目录",
            first_chapter_download_dir.display()
        ))?;

        self.comic_download_dir = Some(comic_download_dir.to_path_buf());

        Ok(())
    }

    #[instrument(level = "error", skip_all, fields(comic_id = self.id, comic_title = self.name))]
    fn update_chapter_infos_fields(&mut self) -> eyre::Result<()> {
        let Some(comic_download_dir) = &self.comic_download_dir else {
            return Err(eyre!("`comic_download_dir`字段为`None`"));
        };

        if !comic_download_dir.exists() {
            return Ok(());
        }

        for entry in WalkDir::new(comic_download_dir)
            .into_iter()
            .filter_map(Result::ok)
        {
            if !entry.is_chapter_metadata() {
                continue;
            }

            let metadata_path = entry.path();

            let metadata_str = std::fs::read_to_string(metadata_path)
                .wrap_err(format!("读取`{}`失败", metadata_path.display()))?;

            let chapter_json: serde_json::Value =
                serde_json::from_str(&metadata_str).wrap_err(format!(
                    "将`{}`反序列化为serde_json::Value失败",
                    metadata_path.display()
                ))?;

            let chapter_id = chapter_json
                .get("chapterId")
                .and_then(serde_json::Value::as_i64)
                .ok_or_eyre(format!("`{}`没有`chapterId`字段", metadata_path.display()))?;

            if let Some(chapter_info) = self
                .chapter_infos
                .iter_mut()
                .find(|chapter| chapter.chapter_id == chapter_id)
            {
                let parent = metadata_path
                    .parent()
                    .ok_or_eyre(format!("`{}`没有父目录", metadata_path.display()))?;
                chapter_info.chapter_download_dir = Some(parent.to_path_buf());
                chapter_info.is_downloaded = Some(true);
                chapter_info.img_count = chapter_json
                    .get("imgCount")
                    .and_then(serde_json::Value::as_i64);
                chapter_info.is_pdf_exported = chapter_json
                    .get("isPdfExported")
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(false);
                chapter_info.is_cbz_exported = chapter_json
                    .get("isCbzExported")
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(false);
            }
        }
        Ok(())
    }

    #[instrument(level = "error", skip_all, fields(comic_id = self.id, comic_title = self.name))]
    fn create_chapter_metadata_for_old_version(
        &self,
        comic_download_dir: &Path,
    ) -> eyre::Result<()> {
        let mut chapter_dirs = HashSet::new();
        for entry in std::fs::read_dir(comic_download_dir)?.filter_map(Result::ok) {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if !file_type.is_dir() {
                continue;
            }
            chapter_dirs.insert(entry.path());
        }

        for chapter_info in &self.chapter_infos {
            let old_chapter_dir = comic_download_dir.join(&chapter_info.chapter_title);
            let old_chapter_dir_exists = chapter_dirs.contains(&old_chapter_dir);
            let old_chapter_metadata_exists = old_chapter_dir.join("章节元数据.json").exists();
            if old_chapter_dir_exists && !old_chapter_metadata_exists {
                // 如果旧版本的章节目录存在，但没有元数据文件，就创建一个
                let mut info = chapter_info.clone();
                info.chapter_download_dir = Some(old_chapter_dir);
                info.is_downloaded = Some(true);
                info.save_chapter_metadata()?;
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{ChapterInfo, Comic, ComicRegion, ExportStatus, LocalState};
    use std::{
        path::PathBuf,
        time::{SystemTime, UNIX_EPOCH},
    };

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default();
        let dir = std::env::temp_dir().join(format!("jmcomic-{tag}-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("创建临时目录失败");
        dir
    }

    fn chapter_info(chapter_id: i64, downloaded: bool, pdf: bool, cbz: bool) -> ChapterInfo {
        ChapterInfo {
            chapter_id,
            chapter_title: format!("第{chapter_id}话"),
            order: chapter_id,
            is_pdf_exported: pdf,
            is_cbz_exported: cbz,
            img_count: None,
            is_downloaded: downloaded.then_some(true),
            chapter_download_dir: None,
        }
    }

    fn comic_with(chapter_infos: Vec<ChapterInfo>) -> Comic {
        Comic {
            id: 188_259,
            name: "测试漫画".to_owned(),
            chapter_infos,
            ..Comic::default()
        }
    }

    #[test]
    fn export_status_counts_only_downloaded_chapters() {
        let mut comic = comic_with(vec![
            chapter_info(1, true, true, false),
            chapter_info(2, true, false, true),
            chapter_info(3, false, true, true),
        ]);

        comic.refresh_export_status();

        let status = comic.export_status.expect("export_status 应该被填充");
        assert_eq!(
            status,
            ExportStatus {
                downloaded_chapters: 2,
                pdf_exported_chapters: 1,
                cbz_exported_chapters: 1,
            }
        );
    }

    #[test]
    fn export_status_falls_back_to_all_chapters() {
        let mut comic = comic_with(vec![chapter_info(1, false, true, false), chapter_info(2, false, false, false)]);

        comic.refresh_export_status();

        let status = comic.export_status.expect("export_status 应该被填充");
        assert_eq!(
            status,
            ExportStatus {
                downloaded_chapters: 2,
                pdf_exported_chapters: 1,
                cbz_exported_chapters: 0,
            }
        );
    }

    #[test]
    fn export_status_is_skipped_when_none() {
        // save_comic_metadata 会先把 export_status 置空再写盘，
        // 所以元数据文件里不应该出现这个字段
        let mut comic = comic_with(vec![chapter_info(1, true, true, true)]);
        comic.export_status = None;

        let value = serde_json::to_value(&comic).expect("序列化失败");

        assert!(value.get("exportStatus").is_none(), "exportStatus 不应写入元数据文件");
        assert!(value.get("export_status").is_none(), "export_status 不应写入元数据文件");
    }

    #[test]
    fn local_state_present_when_images_still_exist() {
        let dir = temp_dir("present");
        std::fs::write(dir.join("0001.webp"), b"x").expect("写入图片失败");

        let mut chapter = chapter_info(1, true, false, false);
        chapter.chapter_download_dir = Some(dir.clone());
        let mut comic = comic_with(vec![chapter]);

        comic.refresh_local_state();

        assert_eq!(comic.local_state, Some(LocalState::Present));
        assert_eq!(comic.missing_chapters, Some(0));
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn local_state_partial_when_some_chapters_lost_images() {
        let kept = temp_dir("kept");
        std::fs::write(kept.join("0001.jpg"), b"x").expect("写入图片失败");
        let emptied = temp_dir("emptied");
        std::fs::write(emptied.join("章节元数据.json"), b"{}").expect("写入元数据失败");

        let mut chapter1 = chapter_info(1, true, false, false);
        chapter1.chapter_download_dir = Some(kept.clone());
        let mut chapter2 = chapter_info(2, true, false, false);
        chapter2.chapter_download_dir = Some(emptied.clone());

        let mut comic = comic_with(vec![chapter1, chapter2]);
        comic.refresh_local_state();

        assert_eq!(comic.local_state, Some(LocalState::Partial));
        assert_eq!(comic.missing_chapters, Some(1));
        std::fs::remove_dir_all(kept).ok();
        std::fs::remove_dir_all(emptied).ok();
    }

    #[test]
    fn local_state_ignores_chapters_that_were_always_empty() {
        // 原站这一章本来就是空的：目录里只有元数据，元数据里记着 0 张图
        let dir = temp_dir("always-empty");
        std::fs::write(dir.join("章节元数据.json"), br#"{"imgCount":0}"#).expect("写入元数据失败");

        let mut chapter = chapter_info(1, true, false, false);
        chapter.chapter_download_dir = Some(dir.clone());
        chapter.img_count = Some(0);

        let mut comic = comic_with(vec![chapter]);
        comic.refresh_local_state();

        assert_eq!(comic.local_state, Some(LocalState::Present));
        assert_eq!(comic.missing_chapters, Some(0));
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn local_state_missing_when_no_downloaded_chapter_remains() {
        let mut comic = comic_with(vec![chapter_info(1, false, false, false)]);
        comic.refresh_local_state();

        assert_eq!(comic.local_state, Some(LocalState::Missing));
    }

    #[test]
    fn mark_as_missing_clears_paths() {
        let mut comic = comic_with(vec![chapter_info(1, true, true, true)]);
        comic.comic_download_dir = Some(PathBuf::from("/tmp/whatever"));
        comic.mark_as_missing();

        assert_eq!(comic.local_state, Some(LocalState::Missing));
        assert!(comic.comic_download_dir.is_none());
        assert!(comic.chapter_infos.iter().all(|c| c.chapter_download_dir.is_none() && c.is_downloaded.is_none()));
    }

    #[test]
    fn region_detects_korean_from_tag() {
        let mut comic = comic_with(vec![]);
        comic.tags = vec!["韓漫".to_owned(), "校園".to_owned()];
        comic.refresh_region();

        assert_eq!(comic.region, Some(ComicRegion::Korean));
    }

    #[test]
    fn region_detects_japanese_from_tag() {
        let mut comic = comic_with(vec![]);
        comic.tags = vec!["日漫".to_owned(), "巨乳".to_owned()];
        comic.refresh_region();

        assert_eq!(comic.region, Some(ComicRegion::Japanese));
    }

    #[test]
    fn region_prefers_korean_when_both_tags_exist() {
        let mut comic = comic_with(vec![]);
        comic.tags = vec!["日漫".to_owned(), "韓漫".to_owned()];
        comic.refresh_region();

        assert_eq!(comic.region, Some(ComicRegion::Korean));
    }

    #[test]
    fn region_detects_japanese_from_kana_in_title_without_tag() {
        let mut comic = comic_with(vec![]);
        comic.name = "性器マッチングアプリで出會った體の相性だけは最高の女".to_owned();
        comic.tags = vec!["巨乳".to_owned(), "中文".to_owned()];
        comic.refresh_region();

        assert_eq!(comic.region, Some(ComicRegion::Japanese));
    }

    #[test]
    fn region_detects_korean_from_hangul_in_author() {
        let mut comic = comic_with(vec![]);
        comic.author = vec!["김작가".to_owned()];
        comic.refresh_region();

        assert_eq!(comic.region, Some(ComicRegion::Korean));
    }

    #[test]
    fn region_falls_back_to_other() {
        let mut comic = comic_with(vec![]);
        comic.tags = vec!["巨乳".to_owned(), "中文".to_owned()];
        comic.refresh_region();

        assert_eq!(comic.region, Some(ComicRegion::Other));
    }

    #[test]
    fn region_matches_english_tag_case_insensitively() {
        let mut comic = comic_with(vec![]);
        comic.tags = vec!["Webtoon".to_owned()];
        comic.refresh_region();

        assert_eq!(comic.region, Some(ComicRegion::Korean));
    }

    #[test]
    fn region_is_skipped_when_none() {
        let comic = comic_with(vec![]);
        let value = serde_json::to_value(&comic).expect("序列化失败");

        assert!(value.get("region").is_none(), "region 不应写入元数据文件");
    }

    #[test]
    fn comic_without_export_status_can_be_deserialized() {
        let comic = comic_with(vec![]);
        let json = serde_json::to_string(&comic).expect("序列化失败");
        let back: Comic = serde_json::from_str(&json).expect("反序列化失败");

        assert!(back.export_status.is_none());
    }
}




