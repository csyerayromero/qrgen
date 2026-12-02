use anyhow::{bail, Context, Result};
use image::{
    imageops::{self, FilterType},
    ImageReader, Luma, Rgb, RgbImage,
};
use qrcode::{EcLevel, QrCode};
use std::env;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        bail!("Usage: qr-maker <image.png/jpg> <text>");
    }

    let image_path = &args[1];
    let text = &args[2];

    // Load the logo
    let logo = ImageReader::open(image_path)?
        .decode()
        .context("Could not decode input image")?;

    // Generate QR with maximum error correction
    let qr = QrCode::with_error_correction_level(
        text.as_bytes(),
        EcLevel::H,
    )?;

    // Render QR code
    let qr_image = qr
        .render::<Luma<u8>>()
        .quiet_zone(true)
        .module_dimensions(12, 12)
        .build();

    // Convert QR to RGB
    let mut output: RgbImage =
        image::DynamicImage::ImageLuma8(qr_image).to_rgb8();

    let qr_width = output.width();
    let qr_height = output.height();

    // Logo maximum dimensions: 18% of QR width
    let max_logo_size = (qr_width as f32 * 0.18) as u32;

    let logo = logo.thumbnail(
        max_logo_size,
        max_logo_size,
    ).to_rgb8();

    let logo_width = logo.width();
    let logo_height = logo.height();

    // White background around logo
    let padding = (qr_width as f32 * 0.015) as u32;

    let background_width = logo_width + padding * 2;
    let background_height = logo_height + padding * 2;

    let background_x = (qr_width - background_width) / 2;
    let background_y = (qr_height - background_height) / 2;

    // Draw white background
    imageops::overlay(
        &mut output,
        &RgbImage::from_pixel(
            background_width,
            background_height,
            Rgb([255, 255, 255]),
        ),
        background_x as i64,
        background_y as i64,
    );

    // Place logo in the centre
    let logo_x = (qr_width - logo_width) / 2;
    let logo_y = (qr_height - logo_height) / 2;

    imageops::overlay(
        &mut output,
        &logo,
        logo_x as i64,
        logo_y as i64,
    );

    // Export
    output.save("qr_with_logo.png")?;

    println!("QR code generated successfully!");
    println!("Output: qr_with_logo.png");

    Ok(())
}

