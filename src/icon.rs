use eframe::egui::IconData;

pub fn make_icon() -> IconData {
    let size = 128;
    let mut rgba = vec![0u8; size * size * 4];

    for y in 0..size {
        for x in 0..size {
            let i = (y * size + x) * 4;

            let cx = x as f64 / size as f64;
            let cy = y as f64 / size as f64;

            let in_rounded = in_rounded_rect(cx, cy, 0.08, 0.08, 0.92, 0.92, 0.15);

            if !in_rounded {
                continue;
            }

            let base_r = 22u8;
            let base_g = 25u8;
            let base_b = 35u8;

            let left_v_bar = cx >= 0.22 && cx <= 0.34 && cy >= 0.30 && cy <= 0.78;
            let right_v_bar = cx >= 0.66 && cx <= 0.78 && cy >= 0.30 && cy <= 0.78;

            let diag_left = {
                let dy = cy - 0.30;
                let t = dy / 0.48;
                let line_x = 0.34 + t * 0.32;
                let in_line = (cx - line_x).abs() < 0.06;
                let in_range = cx >= 0.34 && cx <= 0.66 && cy >= 0.30 && cy <= 0.78;
                in_range && in_line
            };

            let is_m = left_v_bar || right_v_bar || diag_left;

            if is_m {
                let top_slope = (cy - 0.30) / 0.48;
                let blue = lerp_color(top_slope, (60, 110, 180), (90, 160, 230));
                let is_left = left_v_bar || (diag_left && cx < 0.5);
                let is_right = right_v_bar || (diag_left && cx >= 0.5);

                if is_left && is_right {
                    rgba[i + 0] = (blue.0 as u16 + 80) as u8;
                    rgba[i + 1] = (blue.1 as u16 + 160) as u8;
                    rgba[i + 2] = (blue.2 as u16 + 230) as u8;
                } else if is_left {
                    rgba[i + 0] = blue.0;
                    rgba[i + 1] = blue.1;
                    rgba[i + 2] = blue.2;
                } else {
                    rgba[i + 0] = 40 + (blue.0 as u16 / 3) as u8;
                    rgba[i + 1] = 160 + (blue.1 as u16 / 4) as u8;
                    rgba[i + 2] = 90 + (blue.2 as u16 / 4) as u8;
                }
                rgba[i + 3] = 255;
            } else {
                let x_center = (cx - 0.5).abs();
                let y_center = (cy - 0.5).abs();
                let dist = (x_center * x_center + y_center * y_center) as f32;
                let glow = (1.0 - dist * 1.5).max(0.0) * 0.3;

                rgba[i + 0] = (base_r as f32 * (1.0 + glow)) as u8;
                rgba[i + 1] = (base_g as f32 * (1.0 + glow)) as u8;
                rgba[i + 2] = (base_b as f32 * (1.0 + glow)) as u8;
                rgba[i + 3] = 255;
            }
        }
    }

    IconData {
        rgba,
        width: size as u32,
        height: size as u32,
    }
}

fn in_rounded_rect(cx: f64, cy: f64, rx0: f64, ry0: f64, rx1: f64, ry1: f64, r: f64) -> bool {
    if cx < rx0 || cx > rx1 || cy < ry0 || cy > ry1 {
        return false;
    }
    let near_left = cx < rx0 + r;
    let near_right = cx > rx1 - r;
    let near_top = cy < ry0 + r;
    let near_bottom = cy > ry1 - r;

    if near_left && near_top {
        let dx = cx - (rx0 + r);
        let dy = cy - (ry0 + r);
        dx * dx + dy * dy <= r * r
    } else if near_right && near_top {
        let dx = cx - (rx1 - r);
        let dy = cy - (ry0 + r);
        dx * dx + dy * dy <= r * r
    } else if near_left && near_bottom {
        let dx = cx - (rx0 + r);
        let dy = cy - (ry1 - r);
        dx * dx + dy * dy <= r * r
    } else if near_right && near_bottom {
        let dx = cx - (rx1 - r);
        let dy = cy - (ry1 - r);
        dx * dx + dy * dy <= r * r
    } else {
        true
    }
}

fn lerp_color(t: f64, a: (u8, u8, u8), b: (u8, u8, u8)) -> (u8, u8, u8) {
    let t = t.clamp(0.0, 1.0);
    (
        (a.0 as f64 + (b.0 as f64 - a.0 as f64) * t) as u8,
        (a.1 as f64 + (b.1 as f64 - a.1 as f64) * t) as u8,
        (a.2 as f64 + (b.2 as f64 - a.2 as f64) * t) as u8,
    )
}
