//! A whole page that mixes a heading, a full-width paragraph, two columns and two lists. The word
//! boxes are what Windows OCR (en-US) returned for a capture of such a page in Edge; the engine
//! itself dropped the "1" of "1." and kept only the dot.

use super::*;

/// One OCR line per text line: `word@left,top,widthxheight` joined by " | ".
const PAGE: &str = "\
Harbour@62,31,122x22 | Report@194,32,99x28
The@60,92,32x15 | morning@99,92,73x20 | boats@180,92,47x15 | came@234,97,46x10 | back@287,92,39x15 | early@333,92,41x20 | because@381,92,70x15 | the@457,92,28x15 | wind@491,92,41x15 | turned@539,92,57x15 | against@604,92,63x20 | them@672,92,45x15 | before@725,92,55x15 | nine,@788,92,40x18 | and@835,92,31x15 | most@874,94,43x13 | of@923,92,18x15 | the@946,92,28x15 | crews@981,97,48x10 | were@1035,97,42x10 | home@1084,92,49x15
by@61,121,21x20 | lunch@88,121,46x15 | with@141,121,36x15 | half@185,121,32x15 | a@222,126,9x10 | catch.@238,121,49x15
Left@62,190,31x15 | column.@99,190,69x15 | Fuel@175,190,34x15 | prices@217,190,50x20 | rose@274,195,36x10 | again@317,190,46x20 | this@370,190,31x15 | week,@407,190,48x18 | so@463,195,19x10 | the@488,190,28x15 | co-op@522,195,52x15
will@60,219,28x15 | share@95,219,46x15 | one@148,224,32x10 | truck@187,219,43x15 | for@236,219,25x15 | the@267,219,28x15 | long@302,219,37x20 | run@347,224,27x10 | to@381,221,18x13 | the@405,219,28x15 | market@440,219,60x15 | in@507,219,14x15 | town.@528,221,47x13
Right@640,190,45x20 | column.@691,190,68x15 | The@766,190,32x15 | new@805,195,35x10 | crane@846,195,47x10 | on@900,195,21x10 | the@928,190,27x15 | east@962,192,35x13 | pier@1004,190,33x20 | is@1043,190,12x15 | working,@1061,190,74x20
and@639,219,31x15 | it@678,219,10x15 | lifts@695,219,29x15 | a@731,224,9x10 | full@747,219,25x15 | pallet@780,219,48x20 | in@835,219,13x15 | under@856,219,51x15 | a@913,224,9x10 | minute@929,219,60x15 | without@995,219,68x15 | help.@1069,219,41x20
Check@101,286,52x15 | the@159,286,28x15 | nets@194,288,35x13 | on@236,291,21x10 | boat@265,286,39x15 | three@310,286,45x15 | before@363,286,56x15 | Friday,@426,286,55x20 | because@489,286,70x15 | two@565,288,32x13 | of@604,286,18x15 | the@627,286,28x15 | floats@661,286,47x15 | are@715,291,27x10 | cracked@748,286,66x15 | and@821,286,32x15 | will@860,286,27x15 | sink@895,286,33x15 | in@935,286,14x15 | rough@957,286,51x20 | water.@1014,288,53x13
•@79,291,7x7
Paint@102,315,42x15 | the@149,315,28x15 | office@184,315,48x15 | door.@238,315,45x15
•@79,320,7x7
.@91,371,3x2 | Meet@102,359,44x14 | at@152,360,16x13 | the@174,358,28x15 | pier@209,358,33x20 | at@248,360,16x13 | six.@270,358,26x15
2.@80,388,14x14 | Bring@102,387,43x20 | gloves@153,387,55x20 | and@215,387,31x15 | a@254,392,8x10 | flask.@269,387,43x15";

fn page() -> Vec<Vec<OcrWord>> {
    PAGE.lines()
        .map(|line| {
            line.split(" | ")
                .filter_map(|w| {
                    let (text, rect) = w.rsplit_once('@')?;
                    let (x, rest) = rect.split_once(',')?;
                    let (y, size) = rest.split_once(',')?;
                    let (width, height) = size.split_once('x')?;
                    Some(OcrWord {
                        text: text.to_string(),
                        left: x.parse().ok()?,
                        top: y.parse().ok()?,
                        width: width.parse().ok()?,
                        height: height.parse().ok()?,
                    })
                })
                .collect()
        })
        .collect()
}

#[test]
fn ocr_page_paragraph_columns_and_lists_in_one_picture() {
    let expected = "Harbour Report\n\n\
        The morning boats came back early because the wind turned against them before nine, \
        and most of the crews were home by lunch with half a catch.\n\n\
        Left column. Fuel prices rose again this week, so the co-op will share one truck for \
        the long run to the market in town.\n\n\
        Right column. The new crane on the east pier is working, and it lifts a full pallet in \
        under a minute without help.\n\n\
        • Check the nets on boat three before Friday, because two of the floats are cracked and \
        will sink in rough water.\n\
        • Paint the office door.\n\n\
        . Meet at the pier at six.\n\
        2. Bring gloves and a flask.";
    assert_eq!(layout_ocr(&page(), false), expected);
}

#[test]
fn ocr_page_longer_left_column_keeps_its_last_line() {
    use super::tests::ln;
    let lines = [
        ln(
            0.0,
            0.0,
            "Top paragraph runs across the whole page from the left edge over to the right and",
        ),
        ln(0.0, 28.0, "wraps here."),
        ln(0.0, 76.0, "Left side text starts on this line"),
        ln(420.0, 76.0, "Right side text starts on this line"),
        ln(0.0, 104.0, "and goes on to the second line here"),
        ln(420.0, 104.0, "and ends on its second line."),
        ln(0.0, 132.0, "and ends here."),
        ln(
            0.0,
            180.0,
            "A closing line runs across the whole page under both of the columns.",
        ),
    ];
    let want = "Top paragraph runs across the whole page from the left edge over to the right and \
        wraps here.\n\n\
        Left side text starts on this line and goes on to the second line here and ends here.\n\n\
        Right side text starts on this line and ends on its second line.\n\n\
        A closing line runs across the whole page under both of the columns.";
    assert_eq!(layout_ocr(&lines, false), want);
}
