use std::io::Cursor;

use image::{ImageFormat, Rgba, RgbaImage};
use sm_core::{
    save_vectorized_svg, vectorize_image_bytes, VectorizeMode, VectorizeOptions,
};

fn encode_png(img: &RgbaImage) -> Vec<u8> {
    let mut buf = Vec::new();
    img.write_to(&mut Cursor::new(&mut buf), ImageFormat::Png)
        .expect("png encode");
    buf
}

fn make_bw_line_drawing() -> RgbaImage {
    let mut img = RgbaImage::from_pixel(120, 80, Rgba([255, 255, 255, 255]));
    for x in 15..105 {
        for y in 36..44 {
            img.put_pixel(x, y, Rgba([10, 10, 10, 255]));
        }
    }
    for x in 52..68 {
        for y in 26..54 {
            img.put_pixel(x, y, Rgba([10, 10, 10, 255]));
        }
    }
    img
}

fn make_duotone_rubric() -> RgbaImage {
    let mut img = RgbaImage::from_pixel(120, 80, Rgba([255, 255, 255, 255]));
    // Schwarzer Balken links
    for x in 12..52 {
        for y in 20..60 {
            img.put_pixel(x, y, Rgba([20, 20, 20, 255]));
        }
    }
    // Rubrikroter Block rechts
    for x in 68..108 {
        for y in 20..60 {
            img.put_pixel(x, y, Rgba([150, 28, 28, 255]));
        }
    }
    img
}

#[test]
fn bw_mode_emits_viewbox_and_current_color() {
    let png = encode_png(&make_bw_line_drawing());
    let opts = VectorizeOptions {
        mode: VectorizeMode::Bw,
        threshold: 180,
        filter_speckle: 2,
        simplify: 1.0,
        use_current_color: true,
        ..Default::default()
    };
    let res = vectorize_image_bytes(&png, &opts).expect("bw vectorize");
    assert!(res.svg.contains("<svg "));
    assert!(res.svg.contains("viewBox=\"0 0 120 80\""));
    assert!(res.svg.contains("fill=\"currentColor\""));
    assert!(res.svg.contains("<path "));
    assert!(!res.looks_like_photo);
    assert_eq!(res.width, 120);
    assert_eq!(res.height, 80);
    assert_eq!(res.original_bytes, png.len() as u64);
    assert_eq!(res.svg_bytes, res.svg.len() as u64);
}

#[test]
fn transparent_png_does_not_turn_background_black() {
    let mut img = RgbaImage::from_pixel(80, 60, Rgba([0, 0, 0, 0]));
    for x in 20..60 {
        for y in 24..36 {
            img.put_pixel(x, y, Rgba([15, 15, 15, 255]));
        }
    }
    let png = encode_png(&img);
    let res = vectorize_image_bytes(&png, &VectorizeOptions::default()).expect("transparent bw");
    assert!(res.svg.contains("fill=\"currentColor\""));
    assert!(res.svg.contains("<path "));
    // Darf nicht das ganze 80x60-Rechteck füllen
    assert!(!res.svg.contains("M0 0h80v60"));
}

#[test]
fn duotone_mode_separates_primary_and_accent_layers() {
    let png = encode_png(&make_duotone_rubric());
    let opts = VectorizeOptions {
        mode: VectorizeMode::Duotone,
        threshold: 200,
        primary_color: "#1f1f1f".to_string(),
        accent_color: "#8b2626".to_string(),
        use_current_color: true,
        filter_speckle: 2,
        ..Default::default()
    };
    let res = vectorize_image_bytes(&png, &opts).expect("duotone vectorize");
    assert!(res.svg.contains("fill=\"currentColor\""));
    assert!(res.svg.contains("fill=\"#8b2626\""));
    assert!(!res.svg.contains("#ffffff"));
}

#[test]
fn color_mode_reduces_palette_and_strips_white_background() {
    let mut img = RgbaImage::from_pixel(120, 80, Rgba([255, 255, 255, 255]));
    for x in 10..40 {
        for y in 15..65 {
            img.put_pixel(x, y, Rgba([30, 90, 180, 255]));
        }
    }
    for x in 45..75 {
        for y in 15..65 {
            img.put_pixel(x, y, Rgba([210, 160, 40, 255]));
        }
    }
    for x in 80..110 {
        for y in 15..65 {
            img.put_pixel(x, y, Rgba([40, 140, 80, 255]));
        }
    }
    let png = encode_png(&img);
    let opts = VectorizeOptions {
        mode: VectorizeMode::Color,
        max_colors: 4,
        remove_background: true,
        filter_speckle: 2,
        ..Default::default()
    };
    let res = vectorize_image_bytes(&png, &opts).expect("color vectorize");
    assert!(res.svg.contains("<svg "));
    assert!(res.svg.contains("<path "));
    assert!(!res.svg.contains("fill=\"#ffffff\""));
}

#[test]
fn save_vectorized_svg_enforces_allowed_subdirs() {
    let tmp = std::env::temp_dir().join(format!("sm_vec_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).expect("mkdir");
    let src = tmp.join("sig.png");
    std::fs::write(&src, encode_png(&make_bw_line_drawing())).expect("write png");

    // Verbotene Pfade werden abgelehnt
    assert!(save_vectorized_svg(&src, &tmp, "../escape.svg", &VectorizeOptions::default()).is_err());
    assert!(save_vectorized_svg(&src, &tmp, "evil.svg", &VectorizeOptions::default()).is_err());
    assert!(save_vectorized_svg(&src, &tmp, "bilder/vektoren/ok.png", &VectorizeOptions::default()).is_err());

    // Erlaubter Pfad unter bilder/vektoren/ funktioniert
    let saved = save_vectorized_svg(
        &src,
        &tmp,
        "bilder/vektoren/unterschrift.svg",
        &VectorizeOptions::default(),
    )
    .expect("save allowed");
    assert_eq!(saved.relative_path, "bilder/vektoren/unterschrift.svg");
    assert_eq!(saved.vignette_name.as_deref(), Some("unterschrift"));
    assert!(tmp.join("bilder/vektoren/unterschrift.svg").is_file());

    // Erlaubter Pfad unter setzkasten/ funktioniert
    let saved_sk = save_vectorized_svg(
        &src,
        &tmp,
        "setzkasten/mein-paket/szene.svg",
        &VectorizeOptions::default(),
    )
    .expect("save setzkasten");
    assert_eq!(saved_sk.relative_path, "setzkasten/mein-paket/szene.svg");
    assert!(tmp.join("setzkasten/mein-paket/szene.svg").is_file());

    let _ = std::fs::remove_dir_all(&tmp);
}
