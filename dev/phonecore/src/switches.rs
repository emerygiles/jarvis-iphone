//! Reads on/off switches and ticks from the picture's own pixels, because AIs get them wrong.
use crate::brain::Word;

pub fn read(file: &str, words: &[Word]) -> Vec<Word> {
    let Ok(f) = std::fs::File::open(file) else { return vec![] };
    let mut d = png::Decoder::new(f); d.set_transformations(png::Transformations::normalize_to_color8());
    let Ok(mut r) = d.read_info() else { return vec![] };
    let mut buf = vec![0; r.output_buffer_size()];
    let Ok(i) = r.next_frame(&mut buf) else { return vec![] };
    let n = i.color_type.samples(); if n < 3 { return vec![]; }
    find(&buf, i.width as usize, i.height as usize, i.line_size, n, words)
}

/// Each switch becomes a word at its place: "Raise to Wake switch on".
fn find(p: &[u8], w: usize, h: usize, line: usize, n: usize, words: &[Word]) -> Vec<Word> {
    let px = |x: usize, y: usize| { let o = y * line + x * n; [p[o] as i32, p[o + 1] as i32, p[o + 2] as i32] };
    let white = |c: [i32; 3]| c.iter().all(|v| *v > 250);
    let grey = |c: [i32; 3]| c.iter().max().unwrap() - c.iter().min().unwrap() < 14 && !white(c) && c[0] > 35;
    let green = |c: [i32; 3]| c[1] > 150 && c[1] - c[0] > 70 && c[1] - c[2] > 50;
    let close = |a: [i32; 3], b: [i32; 3]| (0..3).all(|k| (a[k] - b[k]).abs() < 10);
    let u = |f: f64| (f * w as f64) as usize; // sizes as parts of the width
    let mut seen: Vec<(usize, usize, usize, bool)> = vec![]; // rows top..bottom, x of the middle, on
    for y in (h / 20..h * 19 / 20).step_by(3) {
        let mut x = u(0.70);
        while x < u(0.97) {
            if !white(px(x, y)) { x += 1; continue; }
            let a = x; while x < w && white(px(x, y)) { x += 1; }
            if !(u(0.055)..u(0.10)).contains(&(x - a)) || x + u(0.025) >= w || a < u(0.07) { continue; } // the knob
            let (l, r) = (px(a - u(0.025), y), px(x + u(0.025), y));
            let on = green(l) && green(px(a - u(0.015), y));
            // Off: the same grey fills the track beside the knob, and ends before the edge of the row.
            let off = !on && grey(r) && close(r, px(x + u(0.012), y)) && !close(r, px((x + u(0.075)).min(w - 1), y)) && !close(r, px(a - u(0.03), y));
            if !on && !off { continue; }
            let mid = if on { a.saturating_sub(u(0.02)) + (x - a) / 2 } else { x - (x - a) / 2 + u(0.02) };
            match seen.iter_mut().find(|s| s.3 == on && s.2.abs_diff(mid) < u(0.03) && y - s.1 <= 9) { Some(s) => s.1 = y, None => seen.push((y, y, mid, on)) }
        }
    }
    let mut out = ticks(&px, w, h, words);
    out.extend(seen.into_iter().filter(|s| s.1 - s.0 > u(0.02)).filter_map(|(t, b, x, on)| {
        let (x, y) = (x as f64 / w as f64, (t + b) as f64 / 2.0 / h as f64);
        let name = words.iter().filter(|k| k.1 < x - 0.1 && (k.2 - y).abs() < 0.02).min_by(|p, q| (p.2 - y).abs().total_cmp(&(q.2 - y).abs()))?;
        Some((format!("{} switch {}", name.0, if on { "on" } else { "off" }), x, y))
    }));
    out
}

/// A tick beside a row, or a disc with a tick cut out, under or beside a name: "Dark (selected)". Apple's are blue; apps also use white, black, red and green discs at the right edge.
fn ticks(px: &impl Fn(usize, usize) -> [i32; 3], w: usize, h: usize, words: &[Word]) -> Vec<Word> {
    let mut out = shape(px, w, h, words, |c| c[2] > 200 && c[2] - c[0] > 120 && c[1] > 90 && c[1] < 190, true);
    let others: [fn([i32; 3]) -> bool; 4] = [|c| c.iter().all(|v| *v > 235), |c| c.iter().all(|v| *v < 45), |c| c[0] > 200 && c[0] - c[1] > 100 && c[0] - c[2] > 60, |c| c[1] > 150 && c[1] - c[0] > 70 && c[1] - c[2] > 40];
    for colour in others { out.extend(shape(px, w, h, words, colour, false)); }
    out
}
fn shape(px: &impl Fn(usize, usize) -> [i32; 3], w: usize, h: usize, words: &[Word], is: impl Fn([i32; 3]) -> bool, apple: bool) -> Vec<Word> {
    let blue = |x: usize, y: usize| is(px(x, y));
    let u = |f: f64| (f * w as f64) as usize;
    let (gap, mut blobs): (usize, Vec<[usize; 5]>) = (u(0.008), vec![]); // left, right, top, bottom, blue points, on a grid of 3
    for y in (h / 20..h * 19 / 20).step_by(3) { for x in (if apple { 0 } else { w * 84 / 100 }..w).step_by(3) {
        if !blue(x, y) { continue; }
        match blobs.iter_mut().rev().find(|b| x + gap >= b[0] && x <= b[1] + gap && y <= b[3] + gap) {
            Some(b) => *b = [b[0].min(x), b[1].max(x), b[2], y, b[4] + 1], None => blobs.push([x, x, y, y, 1]),
        }
    } }
    blobs.into_iter().filter_map(|[l, r, t, b, n]| {
        let (bw, bh) = (r - l + 3, b - t + 3);
        if !(u(0.025)..u(if apple { 0.045 } else { 0.065 })).contains(&bw) || bh * 10 < bw * 6 || bh * 10 > bw * 14 { return None; }
        let fill = n * 900 / (bw * bh); // hundredths of the box that are blue
        let (x, y) = ((l + r) as f64 / 2.0 / w as f64, (t + b) as f64 / 2.0 / h as f64);
        let disc = (60..77).contains(&fill) && bw.abs_diff(bh) <= bw / 6; // a full disc fills 79; the tick is cut out of it
        // The disc must stand out from the row: an empty circle has the row's own colour inside.
        let row = px(l.saturating_sub(u(0.02)), (t + b) / 2); let inside = px(l + bw / 8, (t + b) / 2);
        let disc = disc && (apple || (0..3).any(|k| (row[k] - inside[k]).abs() > 90) && { // a tick is cut out on the upper right, not the upper left; a cross or plus is even
            let cut = |a: usize, b: usize| (t..(t + bh / 2)).step_by(2).flat_map(|y| (a..b).step_by(2).map(move |x| (x, y))).filter(|&(x, y)| !blue(x, y)).count(); cut(l + bw / 2, r) > cut(l, l + bw / 2) + bw * bh / 16 / 25 });
        let bare = apple && (12..50).contains(&fill) && x > 0.84 && !words.iter().any(|k| (k.1 - x).abs() < 0.04 && (k.2 - y).abs() < 0.012);
        if !disc && !bare { return None; }
        let above = words.iter().filter(|k| disc && (k.1 - x).abs() < 0.06 && (0.012..0.05).contains(&(y - k.2))).min_by(|p, q| (y - p.2).total_cmp(&(y - q.2)));
        let beside = words.iter().filter(|k| (k.2 - y).abs() < if apple { 0.015 } else { 0.022 }).min_by(|p, q| (p.2 - y).abs().total_cmp(&(q.2 - y).abs()));
        above.or(beside).map(|k| (format!("{} (selected)", k.0), x, y))
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A settings row with a switch, drawn at phone size.
    fn row(on: bool, back: u8, track: u8) -> Vec<Word> {
        let (w, h) = (1320usize, 2868usize); let mut p = vec![back; w * h * 3];
        for y in 600..690 { for x in 1080..1260 { p[(y * w + x) * 3..][..3].copy_from_slice(&if on { [52, 199, 89] } else { [track; 3] }); } }
        let k = if on { 1150 } else { 1086 };
        for y in 606..684 { for x in k..k + 104 { p[(y * w + x) * 3..][..3].copy_from_slice(&[255; 3]); } }
        find(&p, w, h, w * 3, 3, &[("Wake".into(), 0.2, 645.0 / 2868.0), ("Other".into(), 0.2, 0.5)])
    }
    #[test] fn the_ticked_choice_is_found() {
        let (w, h) = (1320usize, 2868usize);
        let draw = |tick: bool| { let mut p = vec![28u8; w * h * 3];
            for y in 0..50i32 { for x in 0..50i32 {
                if (x - 25).pow(2) + (y - 25).pow(2) > 625 || (tick && ((y - x - 8).abs() < 4 && x < 22 && x > 10 || (x + y - 52).abs() < 5 && x >= 18 && x < 40)) { continue; }
                p[((y as usize + 1130) * w + x as usize + 850) * 3..][..3].copy_from_slice(&[63, 143, 248]);
            } }
            find(&p, w, h, w * 3, 3, &[("Light".into(), 0.34, 0.373), ("Dark".into(), 0.66, 0.373)]) };
        assert_eq!(draw(true)[0].0, "Dark (selected)"); assert!(draw(false).is_empty()); // an unread dot is no tick
    }
    #[test] fn white_ticks_count_and_a_plus_does_not() {
        let (w, h) = (1320usize, 2868usize);
        let draw = |cut: fn(i32, i32) -> bool| { let mut p = vec![20u8; w * h * 3];
            for y in 0..66i32 { for x in 0..66i32 { if (x - 33).pow(2) + (y - 33).pow(2) <= 1089 && !cut(x, y) { p[((y as usize + 660) * w + x as usize + 1203) * 3..][..3].copy_from_slice(&[255; 3]); } } }
            find(&p, w, h, w * 3, 3, &[("bella".into(), 0.23, 0.238)]) };
        assert_eq!(draw(|x, y| ((y - x - 16).abs() < 7 && x > 14 && x < 28) || ((x + y - 72).abs() < 7 && x >= 26 && x < 52))[0].0, "bella (selected)");
        assert!(draw(|x, y| (x - 33).abs() < 4 && (y - 33).abs() < 18 || (y - 33).abs() < 4 && (x - 33).abs() < 18).is_empty()); assert!(draw(|_, _| false).is_empty());
    }
    #[test] fn switches_are_read_exactly() {
        for (back, track) in [(28, 65), (0, 58), (255, 233)] {
            for on in [true, false] { let r = row(on, back, track); assert_eq!(r.len(), 1, "{on} {back}"); assert_eq!(r[0].0, if on { "Wake switch on" } else { "Wake switch off" }); assert!((r[0].1 - 0.886).abs() < 0.03); }
        }
    }
}
