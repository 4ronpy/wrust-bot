use std::io::Cursor;

use ab_glyph::{FontArc, PxScale};
use image::{DynamicImage, ImageBuffer, Rgba, RgbaImage};
use imageproc::drawing::{draw_text_mut, text_size};

use crate::error::{BotError, Result};

pub const SHIP_BG: &str =
    "https://img1.wallspic.com/crops/9/0/2/1/7/171209/171209-anime_eyes_banner_cute-soundcloud-anime-art-drawing-1292x727.png";
pub const PROFILE_BG: &str = "https://media1.tenor.com/m/vVPgFelVA1IAAAAC/blue-box-ao-no-hako.gif";

async fn download(client: &reqwest::Client, url: &str) -> Result<Vec<u8>> {
    let response = client.get(url).send().await?.error_for_status()?;
    let bytes = response.bytes().await?;
    if bytes.len() > 8 * 1024 * 1024 {
        return Err(BotError::InvalidInput("imagen demasiado grande".into()));
    }
    Ok(bytes.to_vec())
}

fn decode(bytes: &[u8]) -> Result<DynamicImage> {
    image::load_from_memory(bytes).map_err(|_| BotError::InvalidInput("imagen no válida".into()))
}

fn circular(image: &DynamicImage, size: u32) -> RgbaImage {
    let resized = image.resize_exact(size, size, image::imageops::FilterType::Lanczos3);
    let mut rgba = resized.to_rgba8();
    let center = size as f32 / 2.0;
    let radius = center - 1.0;
    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 + 0.5 - center;
            let dy = y as f32 + 0.5 - center;
            if dx * dx + dy * dy > radius * radius {
                let pixel = rgba.get_pixel_mut(x, y);
                pixel[3] = 0;
            }
        }
    }
    rgba
}

fn overlay_circle(base: &mut RgbaImage, circle: &RgbaImage, x: i64, y: i64) {
    let (w, h) = circle.dimensions();
    for cy in 0..h {
        for cx in 0..w {
            let px = x + cx as i64;
            let py = y + cy as i64;
            if px < 0 || py < 0 || px >= base.width() as i64 || py >= base.height() as i64 {
                continue;
            }
            let src = *circle.get_pixel(cx, cy);
            if src[3] == 0 {
                continue;
            }
            let dst = base.get_pixel_mut(px as u32, py as u32);
            let alpha = src[3] as f32 / 255.0;
            for c in 0..3 {
                dst[c] = ((src[c] as f32 * alpha) + (dst[c] as f32 * (1.0 - alpha))) as u8;
            }
            dst[3] = 255;
        }
    }
}

fn font(_size: f32) -> Option<FontArc> {
    const CANDIDATES: &[&str] = &[
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ];
    for path in CANDIDATES {
        if let Ok(bytes) = std::fs::read(path) {
            if let Ok(parsed) = FontArc::try_from_vec(bytes) {
                return Some(parsed);
            }
        }
    }
    None
}

fn draw_centered_text(
    image: &mut RgbaImage,
    text: &str,
    scale: f32,
    center_x: i32,
    y: i32,
    color: Rgba<u8>,
) {
    let Some(font) = font(scale) else {
        return;
    };
    let (w, _) = text_size(PxScale::from(scale), &font, text);
    let x = center_x - w as i32 / 2;
    draw_text_mut(image, color, x, y, PxScale::from(scale), &font, text);
}

pub async fn generate_ship(
    client: &reqwest::Client,
    avatar1: &str,
    avatar2: &str,
    percentage: u8,
    name1: &str,
    name2: &str,
) -> Result<Vec<u8>> {
    let (a1, a2) = tokio::join!(download(client, avatar1), download(client, avatar2));
    let avatar1 = decode(&a1?)?;
    let avatar2 = decode(&a2?)?;

    let mut canvas = match download(client, SHIP_BG).await {
        Ok(bg) => decode(&bg)
            .map(|img| img.resize_exact(1100, 520, image::imageops::FilterType::Lanczos3))
            .unwrap_or_else(|_| {
                DynamicImage::ImageRgba8(ImageBuffer::from_pixel(
                    1100,
                    520,
                    Rgba([255, 170, 190, 255]),
                ))
            })
            .to_rgba8(),
        Err(_) => ImageBuffer::from_pixel(1100, 520, Rgba([255, 170, 190, 255])),
    };

    let left = circular(&avatar1, 280);
    let right = circular(&avatar2, 280);
    overlay_circle(&mut canvas, &left, 90, 70);
    overlay_circle(&mut canvas, &right, 730, 70);

    draw_centered_text(
        &mut canvas,
        &format!("{percentage}%"),
        120.0,
        550,
        170,
        Rgba([255, 255, 255, 255]),
    );

    let n1: String = name1.chars().take(18).collect();
    let n2: String = name2.chars().take(18).collect();
    draw_centered_text(&mut canvas, &n1, 36.0, 230, 370, Rgba([255, 255, 255, 255]));
    draw_centered_text(&mut canvas, &n2, 36.0, 870, 370, Rgba([255, 255, 255, 255]));

    encode_png(canvas)
}

pub async fn generate_profile(
    client: &reqwest::Client,
    avatar1: &str,
    avatar2: Option<&str>,
) -> Result<Vec<u8>> {
    let a1 = download(client, avatar1).await?;
    let avatar1 = decode(&a1)?;

    let mut canvas = match download(client, PROFILE_BG).await {
        Ok(bg) => decode(&bg)
            .map(|img| img.resize_exact(1100, 500, image::imageops::FilterType::Lanczos3))
            .unwrap_or_else(|_| {
                DynamicImage::ImageRgba8(ImageBuffer::from_pixel(
                    1100,
                    500,
                    Rgba([25, 30, 60, 255]),
                ))
            })
            .to_rgba8(),
        Err(_) => ImageBuffer::from_pixel(1100, 500, Rgba([25, 30, 60, 255])),
    };

    if let Some(avatar2) = avatar2 {
        let a2 = download(client, avatar2).await?;
        let avatar2 = decode(&a2)?;
        let left = circular(&avatar1, 176);
        let right = circular(&avatar2, 176);
        overlay_circle(&mut canvas, &left, 294, 73);
        overlay_circle(&mut canvas, &right, 624, 109);
    } else {
        let only = circular(&avatar1, 176);
        overlay_circle(&mut canvas, &only, 462, 130);
    }

    encode_png(canvas)
}

fn encode_png(image: RgbaImage) -> Result<Vec<u8>> {
    let mut buffer = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(image)
        .write_to(&mut buffer, image::ImageFormat::Png)
        .map_err(|_| BotError::Internal)?;
    Ok(buffer.into_inner())
}
