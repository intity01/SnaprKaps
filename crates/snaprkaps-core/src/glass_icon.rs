//! The icon family of the bars: 20 x 20 grid, 1.5 px stroke, square ends and corners.
//! Paths are the mock-up's (`docs/design/snapr-018/parts.js`), read by a small SVG path reader.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Icon {
    Region,
    Window,
    FullScreen,
    Screen,
    AllScreens,
    Mic,
    MicOff,
    Speaker,
    SpeakerOff,
    Pause,
    Play,
    Stop,
    Pen,
    Close,
    Trash,
    Folder,
    Chevron,
    Ocr,
    Video,
    ScreenMenu,
    More,
    Arrow,
    Rect,
    Laser,
    Undo,
}

impl Icon {
    pub const ALL: [Self; 25] = [
        Self::Region,
        Self::Window,
        Self::FullScreen,
        Self::Screen,
        Self::AllScreens,
        Self::Mic,
        Self::MicOff,
        Self::Speaker,
        Self::SpeakerOff,
        Self::Pause,
        Self::Play,
        Self::Stop,
        Self::Pen,
        Self::Close,
        Self::Trash,
        Self::Folder,
        Self::Chevron,
        Self::Ocr,
        Self::Video,
        Self::ScreenMenu,
        Self::More,
        Self::Arrow,
        Self::Rect,
        Self::Laser,
        Self::Undo,
    ];

    fn path(self) -> &'static str {
        match self {
            Self::Region => "M3 7V3h4M13 3h4v4M17 13v4h-4M7 17H3v-4",
            Self::Window => "M3 4h14v12H3zM3 7.5h14",
            Self::FullScreen => "M2.5 3.5h15v11h-15zM6 6.5h8v5H6zM7 17.5h6",
            Self::Screen => "M2.5 3.5h15v11h-15zM7 17.5h6",
            Self::AllScreens => "M6.5 3.5h11v8h-11zM4 6.5H2.5v8h11V14M6 17.5h6",
            Self::Mic => "M7.5 5.5a2.5 2.5 0 0 1 5 0v4a2.5 2.5 0 0 1-5 0zM4.5 9.5a5.5 5.5 0 0 0 11 0M10 15v3",
            Self::MicOff => "M7.5 5.5a2.5 2.5 0 0 1 5 0v4a2.5 2.5 0 0 1-5 0zM4.5 9.5a5.5 5.5 0 0 0 11 0M10 15v3M3 3l14 14",
            Self::Speaker => "M3 7.5h3l4-3.5v12l-4-3.5H3zM13 7a4 4 0 0 1 0 6M15 4.5a7.5 7.5 0 0 1 0 11",
            Self::SpeakerOff => "M3 7.5h3l4-3.5v12l-4-3.5H3zM13 8l4 4M17 8l-4 4",
            Self::Pause => "M7 4v12M13 4v12",
            Self::Play => "M6 4l10 6-10 6z",
            Self::Stop => "M5 5h10v10H5z",
            Self::Pen => "M4 16l1-4 8.5-8.5 3 3L8 15zM11.5 5.5l3 3",
            Self::Close => "M5 5l10 10M15 5L5 15",
            Self::Trash => "M3.5 5.5h13M8 5.5V3h4v2.5M5.5 5.5l1 11.5h7l1-11.5",
            Self::Folder => "M2.5 5h5.5l2 2h7.5v9h-15z",
            Self::Chevron => "M5 7.5l5 5 5-5",
            Self::Ocr => "M3 7V3h4M13 3h4v4M17 13v4h-4M7 17H3v-4M7 7.5h6M10 7.5V13",
            Self::Video => "M2.5 5h11v10h-11zM13.5 8.5l4-2.5v8l-4-2.5",
            Self::ScreenMenu => "M2.5 3.5h15v11h-15zM7 17.5h6M7.5 7.5l2.5 2.5l2.5-2.5",
            Self::More => "M3.5 10h2.5M8.75 10h2.5M14 10h2.5",
            Self::Arrow => "M4 16L15.5 4.5M8.5 4h7.5v7.5",
            Self::Rect => "M3.5 5h13v10h-13z",
            Self::Laser => "M10 7.5a2.5 2.5 0 1 0 0 5a2.5 2.5 0 0 0 0-5zM10 2v3M10 15v3M2 10h3M15 10h3",
            Self::Undo => "M7 4L3.5 7.5L7 11M3.5 7.5h8.5a4.25 4.25 0 0 1 0 8.5h-5",
        }
    }

    /// The icon's lines on the 20 x 20 grid.
    pub fn lines(self) -> Vec<Cmd> {
        parse(self.path())
    }
}

/// One step of a path, in absolute coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cmd {
    Move(f32, f32),
    Line(f32, f32),
    Arc {
        radius: f32,
        large: bool,
        clockwise: bool,
        to: (f32, f32),
    },
    Close,
}

fn numbers(s: &str) -> Vec<f32> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for c in s.chars().chain(std::iter::once(' ')) {
        let starts = !(c.is_ascii_digit() || c == '.') || (c == '.' && cur.contains('.'));
        if starts && !cur.is_empty() {
            out.extend(cur.parse::<f32>().ok());
            cur.clear();
        }
        if c.is_ascii_digit() || c == '.' || c == '-' {
            cur.push(c);
        }
    }
    out
}

/// Reads `M L l H h V v a z`, all the family uses. Anything else is skipped.
fn parse(path: &str) -> Vec<Cmd> {
    let mut out = Vec::new();
    let (mut x, mut y, mut start) = (0.0_f32, 0.0_f32, (0.0, 0.0));
    let mut rest = path;
    while let Some(op) = rest.chars().next() {
        let body = &rest[op.len_utf8()..];
        let end = body
            .find(|c: char| c.is_ascii_alphabetic())
            .unwrap_or(body.len());
        let n = numbers(&body[..end]);
        rest = &body[end..];
        let step = match op {
            'M' | 'L' | 'l' => 2,
            'a' => 7,
            'z' => {
                (x, y) = start;
                out.push(Cmd::Close);
                continue;
            }
            _ => 1,
        };
        for (i, v) in n.chunks_exact(step).enumerate() {
            match op {
                'M' | 'L' => (x, y) = (v[0], v[1]),
                'l' => (x, y) = (x + v[0], y + v[1]),
                'H' => x = v[0],
                'h' => x += v[0],
                'V' => y = v[0],
                'v' => y += v[0],
                'a' => (x, y) = (x + v[5], y + v[6]),
                _ => continue,
            }
            out.push(match op {
                'M' if i == 0 => {
                    start = (x, y);
                    Cmd::Move(x, y)
                }
                'a' => Cmd::Arc {
                    radius: v[0],
                    large: v[3] != 0.0,
                    clockwise: v[4] != 0.0,
                    to: (x, y),
                },
                _ => Cmd::Line(x, y),
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glass_look_reads_joined_numbers_and_arcs() {
        assert_eq!(numbers("2.1-3.5.5 4"), vec![2.1, -3.5, 0.5, 4.0]);
        assert_eq!(
            parse("M7.5 5.5a2.5 2.5 0 0 1 5 0v4z"),
            vec![
                Cmd::Move(7.5, 5.5),
                Cmd::Arc {
                    radius: 2.5,
                    large: false,
                    clockwise: true,
                    to: (12.5, 5.5)
                },
                Cmd::Line(12.5, 9.5),
                Cmd::Close,
            ]
        );
    }

    #[test]
    fn glass_look_every_icon_stays_on_the_grid() {
        for icon in Icon::ALL {
            let lines = icon.lines();
            assert!(
                matches!(lines[0], Cmd::Move(..)) && lines.len() > 1,
                "{icon:?}"
            );
            for c in lines {
                let (x, y) = match c {
                    Cmd::Move(x, y) | Cmd::Line(x, y) | Cmd::Arc { to: (x, y), .. } => (x, y),
                    Cmd::Close => continue,
                };
                assert!(
                    (0.0..=20.0).contains(&x) && (0.0..=20.0).contains(&y),
                    "{icon:?}"
                );
            }
        }
    }
}
