//! Renders the tray icon: big percentage number.
//! On Windows uses GDI font rendering for smooth text.

pub fn render(size: usize, percent: Option<u8>) -> Vec<u8> {
    #[cfg(windows)]
    {
        if let Some(buf) = render_gdi(size, percent, [255, 255, 255]) {
            return buf;
        }
    }
    render_bitmap(size, percent)
}

/// Same icon but with coloured digits (green while charging, red when low).
pub fn render_colored(size: usize, percent: Option<u8>, color: [u8; 3]) -> Vec<u8> {
    #[cfg(windows)]
    {
        if let Some(buf) = render_gdi(size, percent, color) {
            return buf;
        }
    }
    render_bitmap(size, percent)
}

#[cfg(windows)]
fn render_gdi(size: usize, percent: Option<u8>, color: [u8; 3]) -> Option<Vec<u8>> {
    use std::mem::zeroed;
    use std::ptr::null_mut;
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::Graphics::Gdi::{
        BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CreateCompatibleDC, CreateDIBSection,
        CreateFontW, DIB_RGB_COLORS, DT_CENTER, DT_SINGLELINE, DT_VCENTER, DeleteDC, DeleteObject,
        DrawTextW, SelectObject, SetBkMode, SetTextColor, TRANSPARENT, HFONT, HGDIOBJ,
    };

    fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }

    unsafe {
        let hdc = CreateCompatibleDC(std::ptr::null_mut());
        if hdc.is_null() { return None; }

        let mut bmi: BITMAPINFO = zeroed();
        bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = size as i32;
        bmi.bmiHeader.biHeight = -(size as i32); // top-down
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB;

        let mut bits: *mut std::ffi::c_void = null_mut();
        let dib = CreateDIBSection(hdc, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if dib.is_null() || bits.is_null() {
            DeleteDC(hdc);
            return None;
        }
        let old = SelectObject(hdc, dib as HGDIOBJ);

        // clear transparent
        std::ptr::write_bytes(bits as *mut u8, 0, size * size * 4);

        let label = match percent { Some(p) => format!("{}", p.min(100)), None => "?".into() };
        // Font size: fill most of the icon
        let font_h = if label.len() >= 3 { (size as i32 * 62 / 100) } else { (size as i32 * 78 / 100) };
        let font: HFONT = CreateFontW(
            -font_h, 0, 0, 0,
            700, // FW_BOLD
            0, 0, 0,
            1, // DEFAULT_CHARSET
            0, 0, 4, // ANTIALIASED_QUALITY (grayscale, smooth on transparent icon)
            0,
            wide("Segoe UI").as_ptr(),
        );
        let old_font = SelectObject(hdc, font as HGDIOBJ);
        SetBkMode(hdc, TRANSPARENT as i32);

        // Black outline by drawing shifted
        SetTextColor(hdc, 0x00000000);
        for (dx, dy) in [(-1,-1),(0,-1),(1,-1),(-1,0),(1,0),(-1,1),(0,1),(1,1),(-2,0),(2,0),(0,-2),(0,2)] {
            let mut rc = RECT { left: dx, top: dy, right: size as i32 + dx, bottom: size as i32 + dy };
            let mut w = wide(&label);
            DrawTextW(hdc, w.as_mut_ptr(), -1, &mut rc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        }
        // White text
        SetTextColor(hdc, (color[0] as u32) | ((color[1] as u32) << 8) | ((color[2] as u32) << 16));
        let mut rc = RECT { left: 0, top: 0, right: size as i32, bottom: size as i32 };
        let mut w = wide(&label);
        DrawTextW(hdc, w.as_mut_ptr(), -1, &mut rc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);

        // Read pixels (BGRA in memory for DIB)
        let mut out = vec![0u8; size * size * 4];
        let src = std::slice::from_raw_parts(bits as *const u8, size * size * 4);
        for i in 0..(size * size) {
            let b = src[i * 4];
            let g = src[i * 4 + 1];
            let r = src[i * 4 + 2];
            // alpha from luminance / presence
            let a = (r as u16).max(g as u16).max(b as u16).min(255) as u8;
            out[i * 4] = r;
            out[i * 4 + 1] = g;
            out[i * 4 + 2] = b;
            out[i * 4 + 3] = a;
        }

        SelectObject(hdc, old_font);
        SelectObject(hdc, old);
        DeleteObject(font as HGDIOBJ);
        DeleteObject(dib as HGDIOBJ);
        DeleteDC(hdc);
        Some(out)
    }
}

fn render_bitmap(size: usize, percent: Option<u8>) -> Vec<u8> {
    // Fallback: simple 3x5/5x7 bitmap (non-Windows)
    struct Canvas { size: usize, px: Vec<[u8; 4]> }
    impl Canvas {
        fn new(size: usize) -> Self { Self { size, px: vec![[0,0,0,0]; size*size] } }
        fn fill_rect(&mut self, x:i32,y:i32,w:i32,h:i32,c:[u8;4]) {
            let x0=x.max(0); let y0=y.max(0); let x1=(x+w).min(self.size as i32); let y1=(y+h).min(self.size as i32);
            for yy in y0..y1 { let row=yy as usize*self.size; for xx in x0..x1 { self.px[row+xx as usize]=c; } }
        }
    }
    const GW:i32=3; const GH:i32=5;
    fn glyph(ch:u8)->[u8;5]{ match ch {
        b'0'=>[0b111,0b101,0b101,0b101,0b111], b'1'=>[0b010,0b110,0b010,0b010,0b111],
        b'2'=>[0b111,0b001,0b111,0b100,0b111], b'3'=>[0b111,0b001,0b111,0b001,0b111],
        b'4'=>[0b101,0b101,0b111,0b001,0b001], b'5'=>[0b111,0b100,0b111,0b001,0b111],
        b'6'=>[0b111,0b100,0b111,0b101,0b111], b'7'=>[0b111,0b001,0b001,0b010,0b010],
        b'8'=>[0b111,0b101,0b111,0b101,0b111], b'9'=>[0b111,0b101,0b111,0b001,0b111],
        _=>[0b010,0b101,0b010,0b000,0b010],
    }}
    fn gon(g:&[u8;5],col:i32,row:i32)->bool{ if col<0||row<0||col>=GW||row>=GH {return false;} (g[row as usize]&(1<<(GW-1-col)))!=0 }
    let mut c = Canvas::new(size);
    let label = match percent { Some(p)=>format!("{}",p.min(100)), None=>"?".into() };
    let chars: Vec<u8> = label.bytes().collect();
    let n = chars.len() as i32;
    let mut scale = ((size as i32 - 2) / GH).max(1);
    loop {
        let gap = scale.max(1);
        let tw = n*GW*scale + (n-1)*gap;
        let th = GH*scale;
        if tw <= size as i32 && th <= size as i32 { break; }
        if scale<=1 {break;}
        scale-=1;
    }
    let gap = scale.max(1);
    let total_w = n*GW*scale + (n-1)*gap;
    let total_h = GH*scale;
    let x0 = (size as i32 - total_w)/2;
    let y0 = (size as i32 - total_h)/2;
    let o=1;
    for pass in 0..2 {
        let color = if pass==0 {[0,0,0,255]} else {[255,255,255,255]};
        for (i,&ch) in chars.iter().enumerate() {
            let g = glyph(ch);
            let gx = x0 + i as i32 * (GW*scale + gap);
            for row in 0..GH { for col in 0..GW { if !gon(&g,col,row){continue;}
                let px=gx+col*scale; let py=y0+row*scale;
                if pass==0 { c.fill_rect(px-o,py-o,scale+o*2,scale+o*2,color); }
                else { c.fill_rect(px,py,scale,scale,color); }
            }}
        }
    }
    c.px.into_iter().flatten().collect()
}

