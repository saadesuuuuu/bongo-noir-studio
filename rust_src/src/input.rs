use crate::config::BongoConfig;
use windows_sys::Win32::Foundation::{POINT, RECT};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_CONTROL, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_MENU, VK_RCONTROL, VK_RMENU,
    VK_RSHIFT, VK_SHIFT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetDesktopWindow, GetForegroundWindow, GetWindowRect, GetWindowTextLengthW,
    GetWindowTextW,
};

pub fn is_key_pressed(vk_code: i32) -> bool {
    if vk_code <= 0 || vk_code >= 256 {
        return false;
    }
    unsafe {
        match vk_code as u16 {
            VK_SHIFT => {
                (GetAsyncKeyState(VK_LSHIFT as i32) as u16 & 0x8000) != 0
                    || (GetAsyncKeyState(VK_RSHIFT as i32) as u16 & 0x8000) != 0
                    || (GetAsyncKeyState(VK_SHIFT as i32) as u16 & 0x8000) != 0
            }
            VK_CONTROL => {
                (GetAsyncKeyState(VK_LCONTROL as i32) as u16 & 0x8000) != 0
                    || (GetAsyncKeyState(VK_RCONTROL as i32) as u16 & 0x8000) != 0
                    || (GetAsyncKeyState(VK_CONTROL as i32) as u16 & 0x8000) != 0
            }
            VK_MENU => {
                (GetAsyncKeyState(VK_LMENU as i32) as u16 & 0x8000) != 0
                    || (GetAsyncKeyState(VK_RMENU as i32) as u16 & 0x8000) != 0
                    || (GetAsyncKeyState(VK_MENU as i32) as u16 & 0x8000) != 0
            }
            _ => (GetAsyncKeyState(vk_code) as u16 & 0x8000) != 0,
        }
    }
}

pub fn any_pressed(codes: &[i32]) -> bool {
    codes.iter().any(|&c| is_key_pressed(c))
}

/// Detect any currently pressed virtual key for interactive keybind recording in the UI!
pub fn poll_any_pressed_vk() -> Option<i32> {
    // Ignore mouse buttons 1, 2, 4, 5, 6 so clicking "Bind" with left click doesn't bind LMB
    for vk in 8..255i32 {
        // Skip generic modifier aliases in favor of specific or keep 16/17/18
        if vk == 160 || vk == 161 || vk == 162 || vk == 163 || vk == 164 || vk == 165 {
            continue;
        }
        if is_key_pressed(vk) {
            return Some(vk);
        }
    }
    None
}

pub fn vk_name(vk: i32) -> String {
    match vk {
        8 => "Backspace".into(),
        9 => "Tab".into(),
        13 => "Enter".into(),
        16 => "Shift".into(),
        17 => "Ctrl".into(),
        18 => "Alt".into(),
        19 => "Pause".into(),
        20 => "CapsLock".into(),
        27 => "Esc".into(),
        32 => "Space".into(),
        33 => "PgUp".into(),
        34 => "PgDn".into(),
        35 => "End".into(),
        36 => "Home".into(),
        37 => "Left".into(),
        38 => "Up".into(),
        39 => "Right".into(),
        40 => "Down".into(),
        45 => "Insert".into(),
        46 => "Delete".into(),
        48..=57 => format!("{}", (vk as u8) as char),
        65..=90 => format!("{}", (vk as u8) as char),
        96..=105 => format!("Num{}", vk - 96),
        106 => "Num*".into(),
        107 => "Num+".into(),
        109 => "Num-".into(),
        110 => "Num.".into(),
        111 => "Num/".into(),
        112..=123 => format!("F{}", vk - 111),
        186 => ";".into(),
        187 => "=".into(),
        188 => ",".into(),
        189 => "-".into(),
        190 => ".".into(),
        191 => "/".into(),
        192 => "`".into(),
        219 => "[".into(),
        220 => "\\".into(),
        221 => "]".into(),
        222 => "'".into(),
        _ => format!("VK_{}", vk),
    }
}

pub fn get_raw_cursor_pos() -> (i32, i32) {
    unsafe {
        let mut pt = POINT { x: 0, y: 0 };
        if GetCursorPos(&mut pt) != 0 {
            (pt.x, pt.y)
        } else {
            (0, 0)
        }
    }
}

pub fn get_desktop_resolution() -> (f64, f64) {
    unsafe {
        let mut rect = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
        let hwnd = GetDesktopWindow();
        if !hwnd.is_null() {
            GetWindowRect(hwnd, &mut rect);
        }
        let w = (rect.right - rect.left).max(640) as f64;
        let h = (rect.bottom - rect.top).max(480) as f64;
        (w, h)
    }
}

/// Exact port of kuroni/bongocat-osu `input::get_xy()`
pub fn get_osu_xy(cfg: &BongoConfig) -> (f64, f64) {
    let (horizontal, vertical) = get_desktop_resolution();
    let osu_x = cfg.resolution.width.max(320) as f64;
    let osu_y = cfg.resolution.height.max(240) as f64;
    let osu_h = cfg.resolution.horizontal_position as f64;
    let osu_v = cfg.resolution.vertical_position as f64;
    let is_letterbox = cfg.resolution.letterboxing;
    let is_left_handed = cfg.decoration.left_handed;

    let mut s_width = horizontal;
    let mut s_height = vertical;
    let mut letter_x = 0.0;
    let mut letter_y = 0.0;

    unsafe {
        let handle = GetForegroundWindow();
        if !handle.is_null() {
            let len = GetWindowTextLengthW(handle);
            if len > 0 && len < 512 {
                let mut buf = vec![0u16; (len + 1) as usize];
                let copied = GetWindowTextW(handle, buf.as_mut_ptr(), (len + 1) as i32);
                let title = String::from_utf16_lossy(&buf[..copied.max(0) as usize]);
                if title.starts_with("osu!") {
                    let mut oblong = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                    GetWindowRect(handle, &mut oblong);
                    s_height = osu_y * 0.8;
                    s_width = s_height * 4.0 / 3.0;
                    if !is_letterbox {
                        letter_x = oblong.left as f64 + ((oblong.right - oblong.left) as f64 - s_width) / 2.0;
                        letter_y = oblong.top as f64 + osu_y * 0.117;
                    } else {
                        let l = (horizontal - osu_x) * (osu_h + 100.0) / 200.0;
                        let r = l + osu_x;
                        letter_x = l + ((r - l) - s_width) / 2.0;
                        letter_y = (vertical - osu_y) * (osu_v + 100.0) / 200.0 + osu_y * 0.117;
                    }
                }
            }
        }

        let mut pt = POINT { x: 0, y: 0 };
        if GetCursorPos(&mut pt) != 0 {
            if !is_letterbox {
                letter_x = (pt.x as f64 / osu_x).floor() * osu_x;
                letter_y = (pt.y as f64 / osu_y).floor() * osu_y;
            }
            let mut fx = (pt.x as f64 - letter_x) / s_width.max(1.0);
            if is_left_handed {
                fx = 1.0 - fx;
            }
            let mut fy = (pt.y as f64 - letter_y) / s_height.max(1.0);
            fx = fx.clamp(0.0, 1.0);
            fy = fy.clamp(0.0, 1.0);
            let x = -97.0 * fx + 44.0 * fy + 184.0;
            let y = -76.0 * fx - 40.0 * fy + 324.0;
            return (x, y);
        }
    }

    (135.0, 265.0)
}

/// Exact port of kuroni/bongocat-osu `input::bezier()`
pub fn bezier(ratio: f64, points: &[f64], length: usize) -> (f64, f64) {
    const FACT: [f64; 22] = [
        0.001,
        0.001,
        0.002,
        0.006,
        0.024,
        0.12,
        0.72,
        5.04,
        40.32,
        362.88,
        3628.8,
        39916.8,
        479001.6,
        6227020.8,
        87178291.2,
        1307674368.0,
        20922789888.0,
        355687428096.0,
        6402373705728.0,
        121645100408832.0,
        2432902008176640.0,
        51090942171709440.0,
    ];
    let nn = (length / 2).saturating_sub(1).min(21);
    let mut xx = 0.0;
    let mut yy = 0.0;
    for point in 0..=nn {
        let tmp = FACT[nn] / (FACT[point] * FACT[nn - point])
            * ratio.powi(point as i32)
            * (1.0 - ratio).powi((nn - point) as i32);
        xx += points[2 * point] * tmp;
        yy += points[2 * point + 1] * tmp;
    }
    (xx / 1000.0, yy / 1000.0)
}

/// Computes Kuvster's procedural Bezier osu! paw geometry (`pss2` 26 points + device top-left position)
pub fn compute_osu_paw_curve(
    x_paw_start: f64,
    y_paw_start: f64,
    x_paw_end: f64,
    y_paw_end: f64,
    x: f64,
    y: f64,
    offset_x: f64,
    offset_y: f64,
) -> (Vec<[f32; 2]>, [f32; 2]) {
    let oof = 6usize;
    let mut pss = Vec::with_capacity(38);
    pss.push(x_paw_start);
    pss.push(y_paw_start);

    let dist = (x_paw_start - x).hypot(y_paw_start - y);
    let centreleft0 = x_paw_start - 0.7237 * dist / 2.0;
    let centreleft1 = y_paw_start + 0.69 * dist / 2.0;

    for i in 1..oof {
        let bez = [x_paw_start, y_paw_start, centreleft0, centreleft1, x, y];
        let (p0, p1) = bezier(i as f64 / oof as f64, &bez, 6);
        pss.push(p0);
        pss.push(p1);
    }
    pss.push(x);
    pss.push(y);

    let mut a = y - centreleft1;
    let mut b = centreleft0 - x;
    let le = a.hypot(b).max(1e-6);
    a = x + a / le * 60.0;
    b = y + b / le * 60.0;

    let dist2 = (x_paw_end - a).hypot(y_paw_end - b);
    let centreright0 = x_paw_end - 0.6 * dist2 / 2.0;
    let centreright1 = y_paw_end + 0.8 * dist2 / 2.0;

    let push = 20.0;
    let mut s = x - centreleft0;
    let mut t = y - centreleft1;
    let le_s = s.hypot(t).max(1e-6);
    s *= push / le_s;
    t *= push / le_s;

    let mut s2 = a - centreright0;
    let mut t2 = b - centreright1;
    let le_s2 = s2.hypot(t2).max(1e-6);
    s2 *= push / le_s2;
    t2 *= push / le_s2;

    for i in 1..oof {
        let bez = [x, y, x + s, y + t, a + s2, b + t2, a, b];
        let (p0, p1) = bezier(i as f64 / oof as f64, &bez, 8);
        pss.push(p0);
        pss.push(p1);
    }
    pss.push(a);
    pss.push(b);

    for i in (1..oof).rev() {
        let bez = [x_paw_end, y_paw_end, centreright0, centreright1, a, b];
        let (p0, p1) = bezier(i as f64 / oof as f64, &bez, 6);
        pss.push(p0);
        pss.push(p1);
    }
    pss.push(x_paw_end);
    pss.push(y_paw_end);

    let mpos0 = (a + x) / 2.0 - 52.0 - 15.0;
    let mpos1 = (b + y) / 2.0 - 34.0 + 5.0;
    let dx = -38.0;
    let dy = -50.0;

    let iter = 25usize;
    let mut pts = Vec::with_capacity(26);
    pts.push([(pss[0] + dx) as f32, (pss[1] + dy) as f32]);
    for i in 1..iter {
        let (p0, p1) = bezier(i as f64 / iter as f64, &pss, 38);
        pts.push([(p0 + dx) as f32, (p1 + dy) as f32]);
    }
    pts.push([(pss[36] + dx) as f32, (pss[37] + dy) as f32]);

    let dev_pos = [
        (mpos0 + dx + offset_x) as f32,
        (mpos1 + dy + offset_y) as f32,
    ];
    (pts, dev_pos)
}
