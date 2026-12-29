use image::{DynamicImage, codecs::jpeg::JpegEncoder, imageops::FilterType};
use std::process::Command;

pub struct Monitor {
    pub name: String,
    pub x: i32,
    pub y: i32,
}
pub fn monitors() -> Vec<Monitor> {
    let Ok(out) = Command::new("hyprctl").args(["-j", "monitors"]).output() else {
        return vec![];
    };
    let mut outputs: Vec<serde_json::Value> =
        serde_json::from_slice(&out.stdout).unwrap_or_default();
    outputs.sort_by_key(|m| m["focused"] != true);
    outputs
        .iter()
        .filter(|m| m["disabled"] != true)
        .filter_map(|m| {
            Some(Monitor {
                name: m["name"].as_str()?.to_owned(),
                x: m["x"].as_i64()? as i32,
                y: m["y"].as_i64()? as i32,
            })
        })
        .collect()
}
pub fn grab(output: &str) -> Option<DynamicImage> {
    let shot = Command::new("timeout")
        .args(["5", "grim", "-o", output, "-s", "1", "-"])
        .output()
        .ok()?;
    if !shot.status.success() {
        return None;
    }
    Some(
        image::load_from_memory(&shot.stdout)
            .ok()?
            .thumbnail(1920, 1080),
    )
}
pub fn signature(frame: &DynamicImage) -> Vec<u8> {
    frame
        .resize_exact(48, 27, FilterType::Triangle)
        .to_luma8()
        .into_raw()
}
pub fn changed(a: &[u8], b: &[u8]) -> bool {
    a.iter()
        .zip(b)
        .filter(|(x, y)| x.abs_diff(**y) > 24)
        .count()
        * 10
        > a.len()
}
pub fn jpeg(frame: &DynamicImage) -> Option<Vec<u8>> {
    let mut bytes = vec![];
    JpegEncoder::new_with_quality(&mut bytes, 82)
        .encode_image(&frame.to_rgb8())
        .ok()?;
    Some(bytes)
}
#[test]
fn scene() {
    let black = DynamicImage::new_rgb8(400, 240);
    let white = black.brighten(255);
    assert!(!changed(
        &signature(&black),
        &signature(&black.brighten(12))
    ));
    assert!(changed(&signature(&black), &signature(&white)));
    assert_eq!(
        image::load_from_memory(&jpeg(&white).unwrap())
            .unwrap()
            .width(),
        400
    )
}
#[test]
#[ignore = "Требуется активный Hyprland"]
fn displays() {
    let screens = monitors();
    assert!(!screens.is_empty());
    for Monitor { name: screen, .. } in screens {
        let f = grab(&screen).unwrap();
        assert!(f.width() <= 1920 && f.height() <= 1080);
        println!("{screen} {}×{}", f.width(), f.height());
    }
}
