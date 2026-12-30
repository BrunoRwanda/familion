use std::collections::BTreeSet;

use cloudinary::upload::{OptionalParameters, Source, Upload, UploadResult};
use umuryango_i18n::{Locale, t};
use uuid::Uuid;

use crate::error::ApiError;

pub const MAX_AVATAR_BYTES: usize = 5 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct CloudinaryConfig {
    pub cloud_name: String,
    pub api_key: String,
    pub api_secret: String,
}

impl CloudinaryConfig {
    pub fn from_env() -> Option<Self> {
        let cloud_name = std::env::var("CLOUDINARY_CLOUD_NAME")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());
        let api_key = std::env::var("CLOUDINARY_API_KEY")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());
        let api_secret = std::env::var("CLOUDINARY_API_SECRET")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());

        if let (Some(cloud_name), Some(api_key), Some(api_secret)) =
            (cloud_name, api_key, api_secret)
        {
            return Some(Self {
                cloud_name,
                api_key,
                api_secret,
            });
        }

        if let Ok(raw_url) = std::env::var("CLOUDINARY_URL")
            && let Some(rest) = raw_url.trim().strip_prefix("cloudinary://")
            && let Some((creds, cloud)) = rest.split_once('@')
            && let Some((key, secret)) = creds.split_once(':')
        {
            let key = key.trim();
            let secret = secret.trim();
            let cloud = cloud.trim();
            if !key.is_empty() && !secret.is_empty() && !cloud.is_empty() {
                return Some(Self {
                    cloud_name: cloud.to_string(),
                    api_key: key.to_string(),
                    api_secret: secret.to_string(),
                });
            }
        }
        None
    }
}

pub fn detect_image_mime(bytes: &[u8], declared_mime: Option<&str>) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        return Some("image/png");
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some("image/jpeg");
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some("image/webp");
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some("image/gif");
    }
    match declared_mime.map(str::trim).unwrap_or("") {
        "image/png" => Some("image/png"),
        "image/jpeg" | "image/jpg" => Some("image/jpeg"),
        "image/webp" => Some("image/webp"),
        "image/gif" => Some("image/gif"),
        _ => None,
    }
}

fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((n >> 12) & 0x3F) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((n >> 6) & 0x3F) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(n & 0x3F) as usize] as char
        } else {
            '='
        });
    }
    out
}

pub async fn upload_avatar_to_cloudinary(
    user_id: Uuid,
    mime_type: &str,
    bytes: &[u8],
    loc: Locale,
) -> Result<String, ApiError> {
    let cfg = CloudinaryConfig::from_env()
        .ok_or_else(|| ApiError::conflict(t(loc, |m| m.settings.cloudinary_not_configured), loc))?;

    let data_url = format!("data:{mime_type};base64,{}", encode_base64(bytes));
    let upload = Upload::new(cfg.api_key, cfg.cloud_name, cfg.api_secret);
    let options = BTreeSet::from([
        OptionalParameters::Folder("familion/avatars".to_string()),
        OptionalParameters::PublicId(format!("user_{user_id}")),
        OptionalParameters::Overwrite(true),
    ]);

    let result = upload
        .image(Source::DataUrl(data_url), &options)
        .await
        .map_err(|e| ApiError::internal(format!("Cloudinary upload failed: {e}"), loc))?;

    match result {
        UploadResult::Response(resp) => Ok(resp.secure_url),
        UploadResult::ResponseWithImageMetadata(resp) => Ok(resp.secure_url),
        UploadResult::Error(err) => Err(ApiError::conflict(
            format!("Cloudinary error: {}", err.error.message),
            loc,
        )),
    }
}
