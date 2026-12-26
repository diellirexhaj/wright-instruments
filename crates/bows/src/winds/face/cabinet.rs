//! All instruments at once, side by side in families. It lies over the picture while it is open.

use super::super::P::*;
use super::super::kinds::*;
use super::{DEEP, GOLD};
use wright_core::face::*;

const FAMILIES: [(&str, &[usize]); 5] = [
    ("Flutes, whistles", &[0, 1, 2, 20, 3, 4, LOW_WHISTLE, 5, 8]),
    ("Bamboo, cane, cedar", &[SHAKUHACHI, BANSURI, DIZI, XIAO, SULING, NEY, KAVAL, QUENA, NATIVE]),
    ("Clarinets, saxophones", &[22, 9, CLARINET_G, 10, TARAGOT, 14, 15, 16, 17]),
    ("Double reeds", &[11, 12, 13, 21, 19, PIRI, CRUMHORN]),
    ("Shawms and pipes", &[SHAWM, ZURNA, SHEHNAI, SUONA, BAGPIPE, GAIDA, UILLEANN, MIJWIZ, HULUSI]),
];

pub fn show(pn: &mut Panel, x: f32, y: f32, w: f32, h: f32) {
    let open = pn.num("cabinet") > 0.5;
    let name = if open { "Close" } else { "All instruments" };
    if pn.button(name, x + w - 134.0, y + h - 36.0, 120.0, 24.0, open) {
        pn.set_num("cabinet", if open { 0.0 } else { 1.0 });
    }
    if !open {
        return;
    }
    let (x, y, w, h) = (x + 12.0, y + 44.0, w - 24.0, h - 86.0);
    light::shadow(&pn.p, pn.rect(x, y, w, h), 10.0, 10.0, 0.45);
    pn.fill(x, y, w, h, 10.0, rgb(0xfbf5e2));
    pn.frame(x, y, w, h, 10.0, 1.3, GOLD);
    let now = pn.pick_of(KIND);
    let step = (w - 16.0) / FAMILIES.len() as f32;
    for (c, (family, kinds)) in FAMILIES.iter().enumerate() {
        let cx = x + 8.0 + c as f32 * step;
        pn.write(Face::Sans, cx + 7.0, y + 15.0, 11.0, Al::Left, rgb(0x7d5210), family);
        pn.line((cx + 7.0, y + 26.0), (cx + step - 9.0, y + 26.0), 1.0, clear(GOLD, 0.7));
        for (j, k) in kinds.iter().enumerate() {
            let (ry, rh) = (y + 31.0 + j as f32 * 22.5, 21.5);
            let hit = pn.touch(("cabinet", *k), pn.rect(cx, ry, step - 3.0, rh), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            if *k == now {
                pn.fill(cx, ry, step - 3.0, rh, 6.0, rgb(0x176e70));
            } else if hit.hovered() {
                pn.fill(cx, ry, step - 3.0, rh, 6.0, clear(GOLD, 0.25));
            }
            let ink = if *k == now { rgb(0xffffff) } else { DEEP };
            pn.write(Face::Sans, cx + 7.0, ry + rh * 0.5, 12.0, Al::Left, ink, NAMES[*k]);
            if hit.clicked() {
                pn.set(KIND, *k as f32);
                pn.set_num("cabinet", 0.0);
            }
        }
    }
}

#[test]
fn every_instrument_is_in_the_cabinet_once() {
    let mut all: Vec<usize> = FAMILIES.iter().flat_map(|f| f.1).copied().collect();
    all.sort_unstable();
    assert_eq!(all, (0..KINDS.len()).collect::<Vec<_>>());
}
