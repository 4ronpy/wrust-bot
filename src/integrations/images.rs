use std::io::Cursor;

use ab_glyph::{Font, FontArc, PxScale};
use image::{DynamicImage, ImageBuffer, Rgba, RgbaImage};
use imageproc::drawing::{draw_text_mut, text_size};

use crate::error::{BotError, Result};

pub const SHIP_BG: &str =
    "https://img1.wallspic.com/crops/9/0/2/1/7/171209/171209-anime_eyes_banner_cute-soundcloud-anime-art-drawing-1292x727.png";
pub const PROFILE_BG: &str = "https://media1.tenor.com/m/vVPgFelVA1IAAAAC/blue-box-ao-no-hako.gif";

async fn download(client: &reqwest::Client, url: &str) -> Result<Vec<u8>> {
    crate::shared::http::fetch_bytes(client, url, 8 * 1024 * 1024).await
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

fn font() -> Option<FontArc> {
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

fn sanitize_name(font: &FontArc, primary: &str, fallback: &str, max_chars: usize) -> String {
    let clean = |s: &str| -> String {
        s.chars()
            .filter(|c| *c == ' ' || font.glyph_id(*c).0 != 0)
            .collect::<String>()
            .trim()
            .to_string()
    };
    let primary = clean(primary);
    if !primary.is_empty() {
        return primary.chars().take(max_chars).collect();
    }
    let fallback = clean(fallback);
    if !fallback.is_empty() {
        return fallback.chars().take(max_chars).collect();
    }
    "Usuario".to_string()
}

#[allow(clippy::too_many_arguments)]
fn draw_centered_text_outlined(
    image: &mut RgbaImage,
    font: &FontArc,
    text: &str,
    scale: f32,
    center_x: i32,
    y: i32,
    fill: Rgba<u8>,
    outline: Rgba<u8>,
    thickness: i32,
) {
    let pscale = PxScale::from(scale);
    let (w, _) = text_size(pscale, font, text);
    let x = center_x - w as i32 / 2;
    for dx in -thickness..=thickness {
        for dy in -thickness..=thickness {
            if dx == 0 && dy == 0 {
                continue;
            }
            draw_text_mut(image, outline, x + dx, y + dy, pscale, font, text);
        }
    }
    draw_text_mut(image, fill, x, y, pscale, font, text);
}

fn fill_rect_alpha(
    base: &mut RgbaImage,
    x: i64,
    y: i64,
    w: u32,
    h: u32,
    color: Rgba<u8>,
    alpha: f32,
) {
    for py in y..y + h as i64 {
        for px in x..x + w as i64 {
            if px < 0 || py < 0 || px >= base.width() as i64 || py >= base.height() as i64 {
                continue;
            }
            let dst = base.get_pixel_mut(px as u32, py as u32);
            for c in 0..3 {
                dst[c] = ((color[c] as f32 * alpha) + (dst[c] as f32 * (1.0 - alpha))) as u8;
            }
            dst[3] = 255;
        }
    }
}

pub async fn generate_ship(
    client: &reqwest::Client,
    avatar1: &str,
    avatar2: &str,
    percentage: u8,
    name1: &str,
    name2: &str,
    fallback1: &str,
    fallback2: &str,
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

    if let Some(font) = font() {
        // Banda oscura semi-transparente para que el porcentaje y los nombres
        // sean legibles sobre fondos claros.
        fill_rect_alpha(&mut canvas, 400, 150, 300, 170, Rgba([0, 0, 0, 255]), 0.35);
        fill_rect_alpha(&mut canvas, 60, 360, 340, 60, Rgba([0, 0, 0, 255]), 0.5);
        fill_rect_alpha(&mut canvas, 700, 360, 340, 60, Rgba([0, 0, 0, 255]), 0.5);

        let outline = Rgba([25, 10, 25, 255]);
        let fill = Rgba([255, 255, 255, 255]);
        draw_centered_text_outlined(
            &mut canvas,
            &font,
            &format!("{percentage}%"),
            110.0,
            550,
            165,
            fill,
            outline,
            4,
        );
        let n1 = sanitize_name(&font, name1, fallback1, 14);
        let n2 = sanitize_name(&font, name2, fallback2, 14);
        draw_centered_text_outlined(
            &mut canvas,
            &font,
            &n1,
            32.0,
            230,
            372,
            fill,
            outline,
            2,
        );
        draw_centered_text_outlined(
            &mut canvas,
            &font,
            &n2,
            32.0,
            870,
            372,
            fill,
            outline,
            2,
        );
    }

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
