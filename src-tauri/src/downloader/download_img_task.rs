use std::{
    io::Cursor,
    ops::ControlFlow,
    path::{Path, PathBuf},
    sync::{atomic::Ordering, Arc},
    time::Duration,
};

use bytes::Bytes;
use eyre::WrapErr;
use image::codecs::png;
use image::codecs::png::PngEncoder;
use image::{ImageFormat, RgbImage};
use tauri::AppHandle;
use tokio::{
    sync::{watch, SemaphorePermit},
    time::sleep,
};
use tracing::instrument;

use crate::{
    downloader::{download_task::DownloadTask, download_task_state::DownloadTaskState},
    extensions::{AppHandleExt, EyreReportToMessage},
    types::DownloadFormat,
    utils,
};

pub struct DownloadImgTask {
    app: AppHandle,
    download_task: Arc<DownloadTask>,
    url: String,
    index: usize,
    temp_download_dir: PathBuf,
    block_num: u32,
}

impl DownloadImgTask {
    pub fn new(
        download_task: Arc<DownloadTask>,
        url: String,
        index: usize,
        temp_download_dir: PathBuf,
        block_num: u32,
    ) -> Self {
        Self {
            app: download_task.app.clone(),
            download_task,
            url,
            index,
            temp_download_dir,
            block_num,
        }
    }

    #[instrument(
        level = "error",
        skip_all,
        fields(
            index = self.index,
            url = self.url,
            comic_id = self.download_task.comic.id,
            comic_title = self.download_task.comic.name,
            chapter_id = self.download_task.chapter_info.chapter_id,
            chapter_title = self.download_task.chapter_info.chapter_title
        )
    )]
    pub async fn process(self) {
        let download_img_task = self.download_img();
        tokio::pin!(download_img_task);

        let mut state_receiver = self.download_task.state_sender.subscribe();
        state_receiver.mark_changed();

        let mut delete_receiver = self.download_task.delete_sender.subscribe();

        let mut permit = None;

        loop {
            let state_is_downloading = *state_receiver.borrow() == DownloadTaskState::Downloading;
            tokio::select! {
                () = &mut download_img_task, if state_is_downloading && permit.is_some() => break,

                control_flow = self.acquire_img_permit(&mut permit), if state_is_downloading && permit.is_none() => {
                    match control_flow {
                        ControlFlow::Continue(()) => {}
                        ControlFlow::Break(()) => break,
                    }
                }

                _ = state_receiver.changed() => {
                    match self.handle_state_change(&mut permit, &mut state_receiver).await {
                        ControlFlow::Continue(()) => {}
                        ControlFlow::Break(()) => break,
                    }
                }

                _ = delete_receiver.changed() => {
                    self.handle_delete_receiver_change(&mut permit).await;
                    return;
                }
            }
        }
    }

    /// 单张图片下载失败会重试 `IMG_RETRY_TIMES` 次，仍失败才放弃。
    /// 图片下载失败不会拖住整章，但会让章节结束时的校验发现缺图。
    async fn download_img_with_retry(&self, url: &str) -> Option<(bytes::Bytes, image::ImageFormat)> {
        const IMG_RETRY_TIMES: u32 = 2;

        let mut last_err: Option<eyre::Report> = None;

        for attempt in 0..=IMG_RETRY_TIMES {
            match self.app.get_jm_client().get_img_data_and_format(url).await {
                Ok(data) => {
                    if attempt > 0 {
                        tracing::info!("图片第`{attempt}`次重试成功: {url}");
                    }
                    return Some(data);
                }
                Err(err) => {
                    last_err = Some(err);

                    if attempt < IMG_RETRY_TIMES {
                        let wait_secs = f64::from(attempt + 1) * 0.5;
                        tracing::warn!(
                            "图片下载失败，{wait_secs}秒后重试（第{}/{IMG_RETRY_TIMES}次）: {url}",
                            attempt + 1
                        );
                        sleep(Duration::from_secs_f64(wait_secs)).await;
                    }
                }
            }
        }

        let err_title = "下载图片失败";
        let message = last_err
            .map(|err| err.to_message())
            .unwrap_or_else(|| "未知错误".to_owned());
        tracing::error!(err_title, message);

        None
    }

    #[instrument(level = "error", skip_all)]
    async fn download_img(&self) {
        let url = &self.url;

        let index_filename = format!("{:04}", self.index + 1);
        let download_format = self.app.get_config().read().download_format;
        let extension = download_format.extension();

        let user_format_path = self
            .temp_download_dir
            .join(format!("{index_filename}.{extension}"));
        let gif_path = self.temp_download_dir.join(format!("{index_filename}.gif"));

        if user_format_path.exists() || gif_path.exists() {
            self.download_task
                .downloaded_img_count
                .fetch_add(1, Ordering::Relaxed);

            self.download_task.emit_download_task_update_event();

            tracing::trace!("图片已存在，跳过下载");
            return;
        }

        tracing::trace!("开始下载图片");

        let (img_data, format) = match self.download_img_with_retry(url).await {
            Some(data) => data,
            None => return,
        };
        let img_data_len = img_data.len() as u64;

        tracing::trace!("图片成功下载到内存");

        let save_path = if format == ImageFormat::Gif {
            gif_path
        } else {
            user_format_path
        };

        if let Err(err) = save_img(
            &save_path,
            download_format,
            self.block_num,
            img_data,
            format,
        )
        .await
        {
            let err_title = "保存图片失败";
            let message = err.to_message();
            tracing::error!(err_title, message);
            return;
        }

        tracing::trace!("图片成功保存到磁盘");

        self.app
            .get_download_manager()
            .byte_per_sec
            .fetch_add(img_data_len, Ordering::Relaxed);

        self.download_task
            .downloaded_img_count
            .fetch_add(1, Ordering::Relaxed);

        self.download_task.emit_download_task_update_event();

        let img_download_interval_sec = self.app.get_config().read().img_download_interval_sec;
        sleep(Duration::from_secs_f64(img_download_interval_sec)).await;
    }

    #[instrument(level = "error", skip_all)]
    async fn acquire_img_permit<'a>(
        &'a self,
        permit: &mut Option<SemaphorePermit<'a>>,
    ) -> ControlFlow<()> {
        tracing::trace!("图片开始排队");

        *permit = match permit.take() {
            Some(permit) => Some(permit),
            None => match self
                .app
                .get_download_manager()
                .inner()
                .img_sem
                .acquire()
                .await
                .map_err(eyre::Report::from)
            {
                Ok(permit) => Some(permit),
                Err(err) => {
                    let err_title = "获取下载图片的permit失败";
                    let message = err.to_message();
                    tracing::error!(err_title, message);
                    return ControlFlow::Break(());
                }
            },
        };

        ControlFlow::Continue(())
    }

    #[instrument(level = "error", skip_all)]
    async fn handle_state_change<'a>(
        &'a self,
        permit: &mut Option<SemaphorePermit<'a>>,
        state_receiver: &mut watch::Receiver<DownloadTaskState>,
    ) -> ControlFlow<()> {
        let state = *state_receiver.borrow();
        if state == DownloadTaskState::Paused {
            sleep(Duration::from_millis(100)).await;
            tracing::trace!("图片暂停下载");
            if let Some(permit) = permit.take() {
                drop(permit);
            }
        } else if state == DownloadTaskState::Failed {
            sleep(Duration::from_millis(100)).await;
            tracing::trace!("图片取消下载");
            if let Some(permit) = permit.take() {
                drop(permit);
            }
        }

        ControlFlow::Continue(())
    }

    #[instrument(level = "error", skip_all)]
    async fn handle_delete_receiver_change<'a>(&'a self, permit: &mut Option<SemaphorePermit<'a>>) {
        if permit.is_some() {
            sleep(Duration::from_millis(100)).await;
        }

        tracing::trace!("图片取消下载");
    }
}

pub fn calculate_block_num(scramble_id: i64, id: i64, filename: &str) -> u32 {
    if id < scramble_id {
        0
    } else if id < 268_850 {
        10
    } else {
        let x = if id < 421_926 { 10 } else { 8 };
        let s = format!("{id}{filename}");
        let s = utils::md5_hex(&s);
        let mut block_num = s.chars().last().unwrap() as u32;
        block_num %= x;
        block_num = block_num * 2 + 2;
        block_num
    }
}

#[instrument(
    level = "error",
    skip_all,
    fields(
        save_path = %save_path.display(),
        download_format = ?download_format,
        block_num = block_num,
        src_format = ?src_format
    )
)]
async fn save_img(
    save_path: &Path,
    download_format: DownloadFormat,
    block_num: u32,
    src_img_data: Bytes,
    src_format: ImageFormat,
) -> eyre::Result<PathBuf> {
    if src_format == ImageFormat::Gif {
        std::fs::write(save_path, src_img_data)
            .wrap_err(format!("保存图片`{}`失败", save_path.display()))?;
        tracing::trace!("图片成功保存到磁盘");
        return Ok(save_path.to_path_buf());
    }

    let save_path = save_path.to_path_buf();
    let current_span = tracing::Span::current();
    let process_img = move || -> eyre::Result<PathBuf> {
        let _enter = current_span.enter();
        let mut src_img = image::load_from_memory(&src_img_data)
            .wrap_err("解码图片失败")?
            .to_rgb8();

        let dst_img = if block_num == 0 {
            src_img
        } else {
            stitch_img(&mut src_img, block_num)
        };

        let mut final_path = save_path.clone();
        let mut dst_img_data = Vec::new();
        match download_format {
            DownloadFormat::Jpeg => {
                dst_img.write_to(&mut Cursor::new(&mut dst_img_data), ImageFormat::Jpeg)?;
            }
            DownloadFormat::Png => {
                let encoder = PngEncoder::new_with_quality(
                    Cursor::new(&mut dst_img_data),
                    png::CompressionType::Best,
                    png::FilterType::default(),
                );
                dst_img.write_with_encoder(encoder)?;
            }
            DownloadFormat::Webp => {
                // WebP 单边最大 16383px，超长条图（例如 740x19000）会直接报 Invalid dimensions。
                // 这种图改用 JPEG 保存，保证能落地；扩展名一起改掉，避免内容和后缀不一致。
                const WEBP_MAX_DIMENSION: u32 = 16_383;
                if dst_img.width() > WEBP_MAX_DIMENSION || dst_img.height() > WEBP_MAX_DIMENSION {
                    tracing::info!(
                        "图片尺寸 {}x{} 超出 WebP 上限 {WEBP_MAX_DIMENSION}，改存为 JPEG",
                        dst_img.width(),
                        dst_img.height()
                    );
                    final_path = save_path.with_extension("jpg");
                    dst_img.write_to(&mut Cursor::new(&mut dst_img_data), ImageFormat::Jpeg)?;
                } else {
                    dst_img.write_to(&mut Cursor::new(&mut dst_img_data), ImageFormat::WebP)?;
                }
            }
        }

        std::fs::write(&final_path, dst_img_data)
            .wrap_err(format!("保存图片`{}`失败", final_path.display()))?;
        Ok(final_path)
    };

    let (sender, receiver) = tokio::sync::oneshot::channel::<eyre::Result<PathBuf>>();
    rayon::spawn(move || {
        let _ = sender.send(process_img());
    });

    let result = receiver.await?;
    tracing::trace!("图片成功保存到磁盘");
    result
}

fn stitch_img(src_img: &mut RgbImage, block_num: u32) -> RgbImage {
    let (width, height) = src_img.dimensions();
    let mut stitched_img = image::ImageBuffer::new(width, height);
    let remainder_height = height % block_num;
    for i in 0..block_num {
        let mut block_height = height / block_num;
        let src_img_y_start = height - (block_height * (i + 1)) - remainder_height;
        let mut dst_img_y_start = block_height * i;
        if i == 0 {
            block_height += remainder_height;
        } else {
            dst_img_y_start += remainder_height;
        }

        for y in 0..block_height {
            let src_y = src_img_y_start + y;
            let dst_y = dst_img_y_start + y;
            for x in 0..width {
                stitched_img.put_pixel(x, dst_y, *src_img.get_pixel(x, src_y));
            }
        }
    }

    stitched_img
}

#[cfg(test)]
mod save_img_tests {
    use super::save_img;
    use crate::types::DownloadFormat;
    use bytes::Bytes;
    use image::{ImageFormat, RgbImage};
    use std::io::Cursor;

    fn build_jpeg(width: u32, height: u32) -> Bytes {
        let img = RgbImage::from_pixel(width, height, image::Rgb([120, 130, 140]));
        let mut buf = Vec::new();
        img.write_to(&mut Cursor::new(&mut buf), ImageFormat::Jpeg)
            .expect("生成测试图片失败");
        Bytes::from(buf)
    }

    fn temp_png_path(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default();
        std::env::temp_dir().join(format!("jmcomic-saveimg-{tag}-{nanos}.webp"))
    }

    #[tokio::test]
    async fn oversized_image_falls_back_to_jpeg() {
        // 高度接近真实场景里的超长条图，超过 WebP 的 16383 上限
        let data = build_jpeg(8, 20_000);
        let path = temp_png_path("tall");

        let saved = save_img(&path, DownloadFormat::Webp, 0, data, ImageFormat::Jpeg)
            .await
            .expect("超长图应该能保存成功");

        assert_eq!(saved.extension().and_then(|e| e.to_str()), Some("jpg"));
        let bytes = std::fs::read(&saved).expect("读取保存的图片失败");
        let format = image::guess_format(&bytes).expect("识别格式失败");
        assert_eq!(format, ImageFormat::Jpeg);
        std::fs::remove_file(&saved).ok();
    }

    #[tokio::test]
    async fn normal_image_stays_webp() {
        let data = build_jpeg(100, 150);
        let path = temp_png_path("normal");

        let saved = save_img(&path, DownloadFormat::Webp, 0, data, ImageFormat::Jpeg)
            .await
            .expect("普通图应该能保存成功");

        assert_eq!(saved.extension().and_then(|e| e.to_str()), Some("webp"));
        let bytes = std::fs::read(&saved).expect("读取保存的图片失败");
        assert_eq!(image::guess_format(&bytes).expect("识别格式失败"), ImageFormat::WebP);
        std::fs::remove_file(&saved).ok();
    }
}
