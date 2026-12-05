//! Toolbar layout without a window: which groups go on which row at a given width, whether
//! there is room for names under the icons, and the names in English or Thai.

use snaprkaps_annotate::Tool;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Group {
    Tools,
    Style,
    History,
    Zoom,
    /// OCR, Save and Copy, kept at the right of the first row when there is room.
    Output,
}

/// Sizes in points.
pub const GAP: f32 = 4.0;
pub const SEP: f32 = 17.0;
pub const MARGIN: f32 = 10.0;
pub const PAD: f32 = 6.0;
pub const ROW_GAP: f32 = 4.0;
pub const LABELLED: f32 = 46.0;
pub const ICON: f32 = 32.0;
pub const DOT: f32 = 20.0;
pub const WIDTH_BTN: f32 = 24.0;
pub const PERCENT: f32 = 52.0;
pub const OCR: f32 = 38.0;
pub const COPY: f32 = 118.0;
pub const SAVE: f32 = 104.0;
/// The narrowest window, in points: the tools fit on one row as icons.
pub const MIN_WIDTH: f32 = 380.0;

fn run(n: usize, w: f32) -> f32 {
    n as f32 * w + n.saturating_sub(1) as f32 * GAP
}

/// Button side: with names under the icons, or icons only.
pub fn button(labels: bool) -> f32 {
    if labels {
        LABELLED
    } else {
        ICON
    }
}

pub fn width(g: Group, labels: bool, colors: usize) -> f32 {
    let b = button(labels);
    match g {
        Group::Tools => run(Tool::ALL.len(), b),
        Group::Style => run(colors.max(1), DOT) + 2.0 * GAP + run(3, WIDTH_BTN),
        // Undo, redo, uncrop.
        Group::History => run(3, b),
        Group::Zoom => 2.0 * ICON + PERCENT + 2.0 * GAP,
        Group::Output => OCR + GAP + SAVE + GAP + COPY,
    }
}

#[derive(Debug, PartialEq)]
pub struct Plan {
    pub labels: bool,
    pub rows: Vec<Vec<Group>>,
}

fn pack(avail: f32, labels: bool, colors: usize) -> Option<Vec<Vec<Group>>> {
    let main = [Group::Tools, Group::Style, Group::History, Group::Zoom];
    if labels
        && [Group::Tools, Group::History]
            .iter()
            .any(|g| width(*g, true, colors) > avail)
    {
        return None;
    }
    let out = width(Group::Output, labels, colors) + SEP;
    let mut rows: Vec<Vec<Group>> = vec![Vec::new()];
    let mut used = 0.0;
    let mut cap = avail - out;
    if width(Group::Tools, labels, colors) > cap {
        cap = avail;
    }
    for g in main {
        let gw = width(g, labels, colors);
        let w = gw + if used > 0.0 { SEP } else { 0.0 };
        if used > 0.0 && used + w > cap {
            rows.push(Vec::new());
            used = 0.0;
            cap = avail;
        }
        used += if used > 0.0 { w } else { gw };
        rows.last_mut().expect("never empty").push(g);
    }
    // Copy and Save: top right when the first row kept room for them, else wherever they fit.
    if avail - row_width(&rows[0], labels, colors) >= out {
        rows[0].push(Group::Output);
    } else if let Some(last) = rows
        .last_mut()
        .filter(|r| avail - row_width(r, labels, colors) >= out)
    {
        last.push(Group::Output);
    } else {
        rows.push(vec![Group::Output]);
    }
    Some(rows)
}

fn row_width(row: &[Group], labels: bool, colors: usize) -> f32 {
    let sum: f32 = row.iter().map(|g| width(*g, labels, colors)).sum();
    sum + row.len().saturating_sub(1) as f32 * SEP
}

/// The layout for a toolbar `width` points wide. Names under the icons unless they would
/// need more rows than icons alone.
pub fn plan(width: f32, colors: usize) -> Plan {
    let avail = width.max(MIN_WIDTH) - 2.0 * MARGIN;
    let icons = pack(avail, false, colors).unwrap_or_else(|| {
        vec![vec![
            Group::Tools,
            Group::Style,
            Group::History,
            Group::Zoom,
            Group::Output,
        ]]
    });
    match pack(avail, true, colors) {
        Some(rows) if rows.len() <= icons.len() => Plan { labels: true, rows },
        _ => Plan {
            labels: false,
            rows: icons,
        },
    }
}

/// Toolbar height in points for an already-computed `Plan`.
pub fn height_for(p: &Plan) -> f32 {
    let n = p.rows.len() as f32;
    n * button(p.labels) + (n - 1.0) * ROW_GAP + 2.0 * PAD
}

/// Toolbar height in points for a window `width` points wide.
pub fn height(width: f32, colors: usize) -> f32 {
    height_for(&plan(width, colors))
}

/// Names shown in the toolbar.
pub struct Names {
    pub thai: bool,
}

impl Names {
    pub fn tool(&self, t: Tool) -> &'static str {
        let (en, th) = match t {
            Tool::Select => ("Select", "เลือก"),
            Tool::Arrow => ("Arrow", "ลูกศร"),
            Tool::Rect => ("Box", "กรอบ"),
            Tool::Pen => ("Pen", "ปากกา"),
            Tool::Highlight => ("Marker", "ไฮไลต์"),
            Tool::Text => ("Text", "ข้อความ"),
            Tool::Step => ("Step", "ลำดับ"),
            Tool::Blur => ("Blur", "เบลอ"),
            Tool::Pixelate => ("Mosaic", "โมเสก"),
            Tool::Crop => ("Crop", "ครอป"),
        };
        self.pick(en, th)
    }

    pub fn pick(&self, en: &'static str, th: &'static str) -> &'static str {
        if self.thai {
            th
        } else {
            en
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wide_window_has_one_labelled_row_with_copy_at_the_right() {
        let p = plan(1400.0, 8);
        assert!(p.labels);
        assert_eq!(p.rows.len(), 1);
        assert_eq!(p.rows[0].last(), Some(&Group::Output));
    }

    #[test]
    fn copy_stays_on_the_first_row_when_the_rest_wraps() {
        let p = plan(1000.0, 8);
        assert!(p.labels);
        assert_eq!(p.rows.len(), 2);
        assert!(p.rows[0].contains(&Group::Output));
    }

    #[test]
    fn groups_follow_r3_order() {
        let p = plan(1400.0, 8);
        assert!(p.labels);
        assert_eq!(p.rows.len(), 1);
        let flat: Vec<Group> = p
            .rows
            .iter()
            .flatten()
            .copied()
            .filter(|g| *g != Group::Output)
            .collect();
        assert_eq!(
            flat,
            [Group::Tools, Group::Style, Group::History, Group::Zoom]
        );
        assert_eq!(p.rows[0].last(), Some(&Group::Output));
    }

    #[test]
    fn custom_palette_width_scales_with_color_count() {
        assert!(width(Group::Style, true, 16) > width(Group::Style, true, 8));
        let p = plan(1400.0, 16);
        for row in &p.rows {
            assert!(
                row_width(row, p.labels, 16) <= 1400.0 - 2.0 * MARGIN,
                "{row:?}"
            );
        }
        assert!(plan(MIN_WIDTH, 16).rows.len() > 1);
    }

    #[test]
    fn every_width_fits_every_row() {
        let mut last = usize::MAX;
        for w in (380..2000).step_by(10) {
            let w = w as f32;
            let p = plan(w, 8);
            for row in &p.rows {
                assert!(
                    row_width(row, p.labels, 8) <= w - 2.0 * MARGIN,
                    "{w}: {row:?}"
                );
            }
            let n: usize = p.rows.iter().map(|r| r.len()).sum();
            assert_eq!(n, 5, "{w}: every group once");
            assert!(
                p.rows.len() <= last,
                "{w}: a wider window never needs more rows"
            );
            last = p.rows.len();
        }
    }

    #[test]
    fn the_narrowest_window_still_shows_everything() {
        let p = plan(MIN_WIDTH, 8);
        assert!(!p.rows.is_empty());
        assert!(height(100.0, 8) == height(MIN_WIDTH, 8));
    }

    #[test]
    fn names_follow_the_language() {
        assert_eq!(Names { thai: false }.tool(Tool::Pen), "Pen");
        assert_eq!(Names { thai: true }.tool(Tool::Pen), "ปากกา");
    }

    #[test]
    fn output_width_includes_ocr_save_and_copy() {
        assert_eq!(width(Group::Output, true, 8), OCR + GAP + SAVE + GAP + COPY);
    }
}
