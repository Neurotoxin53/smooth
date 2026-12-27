//! Where the islands go: side by side, the whole row in the middle of the screen.

use crate::{rect, Rect};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item<K> {
    pub kind: K,
    pub w: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed<K> {
    pub kind: K,
    pub x: f32,
    pub w: f32,
}

/// A row of islands, centred as a whole.
pub fn row<K: Copy>(items: &[Item<K>], width: f32, gap: f32) -> Vec<Placed<K>> {
    row_in(items, 0.0, width, gap)
}

/// A row of islands, centred in the stretch from `from` to `to`.
pub fn row_in<K: Copy>(items: &[Item<K>], from: f32, to: f32, gap: f32) -> Vec<Placed<K>> {
    if items.is_empty() {
        return Vec::new();
    }
    let total = items.iter().map(|i| i.w + gap).sum::<f32>() - gap;
    row_at(items, from + ((to - from - total) / 2.0).round(), gap)
}

/// A row of islands, starting at `x`.
pub fn row_at<K: Copy>(items: &[Item<K>], mut x: f32, gap: f32) -> Vec<Placed<K>> {
    let mut out = Vec::with_capacity(items.len());
    for i in items {
        out.push(Placed { kind: i.kind, x, w: i.w });
        x += i.w + gap;
    }
    out
}

fn span<K>(items: &[Item<K>], gap: f32) -> f32 {
    if items.is_empty() {
        0.0
    } else {
        items.iter().map(|i| i.w + gap).sum::<f32>() - gap
    }
}

fn overlaps<K>(placed: &[Placed<K>], gap: f32) -> bool {
    let mut order: Vec<_> = placed.iter().collect();
    order.sort_by(|a, b| a.x.total_cmp(&b.x));
    order.windows(2).any(|w| w[0].x + w[0].w + gap > w[1].x + 0.01)
}

/// Islands held to an end stand there; the rest stay in the middle of what is left.
/// With nothing held, this is `row`. If the groups cannot sit without covering each other,
/// the whole row is centred as before.
pub fn place_held<K: Copy + PartialEq>(items: &[Item<K>], width: f32, gap: f32, margin: f32, left: &[K], right: &[K]) -> Vec<Placed<K>> {
    if items.is_empty() {
        return Vec::new();
    }
    if left.is_empty() && right.is_empty() {
        return row(items, width, gap);
    }
    let (mut held_left, mut rest, mut held_right) = (Vec::new(), Vec::new(), Vec::new());
    for i in items {
        if left.contains(&i.kind) {
            held_left.push(*i);
        } else if right.contains(&i.kind) {
            held_right.push(*i);
        } else {
            rest.push(*i);
        }
    }
    // Pins that name islands not on the bar count as nothing held.
    if held_left.is_empty() && held_right.is_empty() {
        return row(items, width, gap);
    }
    let (left_w, right_w) = (span(&held_left, gap), span(&held_right, gap));
    let from = if held_left.is_empty() { 0.0 } else { margin + left_w + gap };
    let to = if held_right.is_empty() { width } else { width - margin - right_w - gap };
    let mut out = row_at(&held_left, margin, gap);
    out.extend(row_in(&rest, from, to, gap));
    if !held_right.is_empty() {
        out.extend(row_at(&held_right, width - margin - right_w, gap));
    }
    if overlaps(&out, gap) {
        row(items, width, gap)
    } else {
        out
    }
}

/// One island of a row takes a different width and the others make room for it. `hold` says which
/// point of it stays where it was: 0 is the left edge, 1 the right one. Who no longer fits is left out.
pub fn grow<K: Copy + PartialEq>(row: &[Placed<K>], who: K, w: f32, hold: f32, width: f32, gap: f32, margin: f32) -> Vec<Placed<K>> {
    let Some(at) = row.iter().position(|p| p.kind == who) else { return row.to_vec() };
    let (old, last) = (row[at], (width - margin - w).max(margin));
    let new = Placed { x: (old.x + (old.w - w) * hold).round().clamp(margin, last), w, ..old };
    let mut out = vec![new];
    let mut x = new.x;
    for p in row[..at].iter().rev() {
        x -= gap + p.w;
        if x < margin {
            break;
        }
        out.insert(0, Placed { x, ..*p });
    }
    let mut x = new.x + new.w + gap;
    for p in &row[at + 1..] {
        if x + p.w > width - margin {
            break;
        }
        out.push(Placed { x, ..*p });
        x += p.w + gap;
    }
    out
}

/// How many apps fit. With overflow one slot goes to the "more" button.
pub fn fit_apps(count: usize, slot: f32, pad: f32, room: f32) -> usize {
    let slots = ((room - pad) / slot).floor().max(1.0) as usize;
    if count <= slots {
        count
    } else {
        slots.saturating_sub(1)
    }
}

/// Where a dragged thing belongs, given the centres of all things in order (its own included).
/// A neighbour gives way only once the pointer passes its centre.
pub fn drop_index(centres: &[f32], from: usize, x: f32) -> usize {
    let mut i = from;
    while i + 1 < centres.len() && x > centres[i + 1] {
        i += 1;
    }
    while i > 0 && x < centres[i - 1] {
        i -= 1;
    }
    i
}

pub fn move_item<T>(v: &mut Vec<T>, from: usize, to: usize) {
    if from != to && from < v.len() && to < v.len() {
        let x = v.remove(from);
        v.insert(to, x);
    }
}

/// Where a window of that size goes when it is dropped at a point: around it, but never over the
/// edges of `work`, and no larger than that.
pub fn land(size: (f32, f32), at: (f32, f32), work: Rect) -> Rect {
    let (w, h) = (size.0.min(work.w), size.1.min(work.h));
    let within = |v: f32, a: f32, b: f32| v.clamp(a, b.max(a)).round();
    rect(within(at.0 - w / 2.0, work.x, work.right() - w), within(at.1 - h / 2.0, work.y, work.bottom() - h), w, h)
}

/// Tight bounding box `(x, y, w, h)` covering `boxes`, clamped to `0..w` and `0..h`.
/// Empty input yields `(0, 0, 1, 1)` so an input window stays tiny and never spans the screen.
pub fn input_bounds(boxes: &[(i32, i32, i32, i32, i32)], w: i32, h: i32) -> (i32, i32, i32, i32) {
    let (mw, mh) = (w.max(0), h.max(0));
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for &(l, t, r, b, _) in boxes {
        let (l, t, r, b) = (l.clamp(0, mw), t.clamp(0, mh), r.clamp(0, mw), b.clamp(0, mh));
        if r > l && b > t {
            min_x = min_x.min(l);
            min_y = min_y.min(t);
            max_x = max_x.max(r);
            max_y = max_y.max(b);
        }
    }
    if min_x < max_x && min_y < max_y {
        (min_x, min_y, max_x - min_x, max_y - min_y)
    } else {
        (0, 0, 1, 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_dropped_window_stays_on_its_screen() {
        let work = rect(-1920.0, 360.0, 1920.0, 1040.0);
        assert_eq!(land((800.0, 600.0), (-960.0, 880.0), work), rect(-1360.0, 580.0, 800.0, 600.0));
        assert_eq!(land((800.0, 600.0), (-1919.0, 361.0), work), rect(-1920.0, 360.0, 800.0, 600.0));
        assert_eq!(land((800.0, 600.0), (-1.0, 1399.0), work), rect(-800.0, 800.0, 800.0, 600.0));
        assert_eq!(land((2560.0, 1400.0), (-5.0, 900.0), work), work);
    }
    fn it(k: char, w: f32) -> Item<char> {
        Item { kind: k, w }
    }
    fn even(p: &[Placed<char>]) -> bool {
        p.windows(2).all(|w| (w[1].x - w[0].x - w[0].w - 8.0).abs() < 1e-3)
    }
    #[test]
    fn the_row_is_centred_whatever_is_in_it() {
        for items in [vec![it('p', 230.0)], vec![it('s', 232.0), it('p', 230.0), it('a', 346.0), it('i', 96.0)], vec![it('p', 200.0), it('a', 300.0)]] {
            let p = row(&items, 1920.0, 8.0);
            let last = p.last().unwrap();
            assert!(even(&p) && p.len() == items.len(), "{p:?}");
            assert!((p[0].x - (1920.0 - last.x - last.w)).abs() <= 1.0, "{p:?}");
        }
    }
    #[test]
    fn held_rows_start_and_centre_where_they_are_told() {
        assert_eq!(row_at(&[it('l', 100.0), it('m', 50.0)], 8.0, 8.0), [Placed { kind: 'l', x: 8.0, w: 100.0 }, Placed { kind: 'm', x: 116.0, w: 50.0 }]);
        assert_eq!(row_in(&[it('c', 200.0)], 400.0, 1200.0, 8.0), [Placed { kind: 'c', x: 700.0, w: 200.0 }]);
        assert_eq!(row_in(&[it('c', 200.0)], 0.0, 1200.0, 8.0), row(&[it('c', 200.0)], 1200.0, 8.0));
        assert!(row_in::<char>(&[], 0.0, 100.0, 8.0).is_empty() && row_at::<char>(&[], 8.0, 8.0).is_empty());
    }
    #[test]
    fn held_islands_stand_at_the_ends_or_the_row_stays_centred() {
        let items = [it('l', 100.0), it('c', 200.0), it('r', 80.0)];
        assert_eq!(place_held(&items, 1200.0, 8.0, 8.0, &[], &[]), row(&items, 1200.0, 8.0));
        assert_eq!(place_held(&items, 1200.0, 8.0, 8.0, &['x'], &['y']), row(&items, 1200.0, 8.0), "pins that are not on the bar");
        let held = place_held(&items, 1200.0, 8.0, 8.0, &['l'], &['r']);
        assert_eq!(held[0], Placed { kind: 'l', x: 8.0, w: 100.0 });
        assert_eq!(held[2], Placed { kind: 'r', x: 1112.0, w: 80.0 });
        assert_eq!(held[1], Placed { kind: 'c', x: 510.0, w: 200.0 });
        assert!(!overlaps(&held, 8.0));
        let left_only = place_held(&items, 1200.0, 8.0, 8.0, &['l'], &[]);
        assert_eq!(left_only[0].x, 8.0);
        assert!(!overlaps(&left_only, 8.0));
        let right_only = place_held(&items, 1200.0, 8.0, 8.0, &[], &['r']);
        assert_eq!(right_only.last().unwrap().x + 80.0, 1192.0);
        assert!(!overlaps(&right_only, 8.0));
        let empty_rest = place_held(&[it('l', 100.0), it('r', 80.0)], 1200.0, 8.0, 8.0, &['l'], &['r']);
        assert_eq!(empty_rest, [Placed { kind: 'l', x: 8.0, w: 100.0 }, Placed { kind: 'r', x: 1112.0, w: 80.0 }]);
        // Too narrow for the held groups and the rest: keep the old centred row rather than cover islands.
        let tight = [it('l', 100.0), it('c', 200.0), it('r', 80.0)];
        assert_eq!(place_held(&tight, 300.0, 8.0, 8.0, &['l'], &['r']), row(&tight, 300.0, 8.0));
        assert!(place_held::<char>(&[], 1200.0, 8.0, 8.0, &['l'], &['r']).is_empty());
        // An island named on both ends stays on the left, matching Config::repair.
        let both = place_held(&items, 1200.0, 8.0, 8.0, &['c'], &['c', 'r']);
        assert_eq!(both[0].kind, 'c');
        assert_eq!(both.last().unwrap().kind, 'r');
    }
    #[test]
    fn neighbours_step_back_from_the_one_that_grows() {
        let r = row(&[it('s', 200.0), it('p', 200.0), it('a', 300.0)], 1200.0, 8.0);
        let p = grow(&r, 'p', 400.0, 0.5, 1200.0, 8.0, 8.0);
        assert!(even(&p) && p.len() == 3);
        assert_eq!(p[1].x + 200.0, r[1].x + 100.0, "it stays over the same place");
        // The one at the end grows outwards and nobody has to move.
        let p = grow(&r, 's', 300.0, 1.0, 1200.0, 8.0, 8.0);
        assert_eq!((p[0].x + p[0].w, p[1], p[2]), (r[0].x + r[0].w, r[1], r[2]));
    }
    #[test]
    fn what_grows_stays_on_the_screen() {
        let r = row(&[it('w', 100.0), it('s', 200.0), it('p', 200.0), it('a', 300.0)], 1000.0, 8.0);
        let p = grow(&r, 's', 400.0, 1.0, 1000.0, 8.0, 8.0);
        assert_eq!(p[0], Placed { kind: 's', x: 8.0, w: 400.0 });
        assert!(even(&p) && p.last().unwrap().x + p.last().unwrap().w <= 992.0);
        assert_eq!(p.iter().map(|p| p.kind).collect::<String>(), "spa", "the outermost gives way");
    }
    #[test]
    fn overflow_keeps_room_for_more() {
        assert_eq!(fit_apps(5, 40.0, 10.0, 210.0), 5);
        assert_eq!(fit_apps(6, 40.0, 10.0, 210.0), 4);
        assert_eq!(fit_apps(3, 40.0, 10.0, 0.0), 0);
    }
    #[test]
    fn neighbours_wait_for_the_pointer() {
        let c = [20.0, 60.0, 100.0, 140.0];
        assert_eq!(drop_index(&c, 1, 95.0), 1);
        assert_eq!(drop_index(&c, 1, 101.0), 2);
        assert_eq!(drop_index(&c, 1, 500.0), 3);
        assert_eq!(drop_index(&c, 3, 19.0), 0);
        let mut v = vec![1, 2, 3, 4];
        move_item(&mut v, 0, 2);
        assert_eq!(v, [2, 3, 1, 4]);
    }
    #[test]
    fn input_bounds_tightly_wraps_active_regions() {
        assert_eq!(input_bounds(&[], 1920, 1080), (0, 0, 1, 1));
        assert_eq!(input_bounds(&[(500, 500, 500, 520, 0), (-50, -50, -10, -10, 0)], 1920, 1080), (0, 0, 1, 1));
        let bar_and_panel = [(400, 1020, 1520, 1080, 20), (760, 420, 1160, 1020, 24)];
        let b = input_bounds(&bar_and_panel, 1920, 1080);
        assert_eq!(b, (400, 420, 1120, 660));
        assert!(b.2 < 1920 && b.3 < 1080);
        assert_eq!(input_bounds(&[(-40, 1030, 2000, 1120, 18)], 1920, 1080), (0, 1030, 1920, 50));
    }
}
