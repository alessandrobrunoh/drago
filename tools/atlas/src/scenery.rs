//! Ground, plants, ruins and treasure. Prop coordinates start at the foot.
use crate::{Point, paint::Canvas, palette::*};

const GROUND: [Ramp; 10] = [
    GRASS_MEADOW,
    GRASS_FOREST,
    GROUND_ROCKS,
    GROUND_ASH,
    TRAIL_MEADOW,
    TRAIL_FOREST,
    TRAIL_ROCKS,
    TRAIL_ASH,
    ARENA,
    GRASS_SKY,
];

// Two screen pixels per step. The half-open intervals on both ground axes
// assign every pixel to exactly one diamond, even at four-way junctions.
fn diamond(mut paint: impl FnMut(Point, i32, i32)) {
    for y in 0..24 {
        let inset = 1 + 2 * (11 - y).max(y - 12);
        for x in inset..48 - inset {
            paint((x, y), x + 2 * y - 23, 24 - x + 2 * y);
        }
    }
}

pub fn tile(c: &mut Canvas, row: usize, v: usize) {
    let ramp = GROUND[row];
    diamond(|p, u, w| {
        let tone = if row != 8 {
            1
        } else if u >= 46 || w >= 46 || u.min(47 - u) + w.min(47 - w) < 5 {
            0
        } else if u < 2 || w < 2 {
            2
        } else {
            1
        };
        c.dot(p, ramp[tone]);
    });
    let (a, b) = [
        ((13, 9), (28, 14)),
        ((22, 6), (9, 13)),
        ((30, 8), (17, 15)),
        ((18, 12), (31, 10)),
    ][v];
    match row {
        0 | 1 | 9 => {
            let tuft: &[&str] = match v {
                0 => &["..22..", "2.22.22", "222222", ".0000"],
                1 => &[".00.00", "..000"],
                2 => &["....22", "22.22", ".222.", "..0000"],
                _ => &["00000", "..00000"],
            };
            c.stamp(a, tuft, &ramp);
            if v != 1 {
                c.stamp(b, &[".2222", "222....22"], &ramp);
            }
        }
        2 | 3 => {
            c.stamp(a, &["..22222", ".11111100", "00000000"], &ramp);
            c.stamp(b, &["...00000", ".000", "00"], &ramp);
        }
        4..=7 => {
            c.stamp(a, &[".2222", "000000..00"], &ramp);
            if v != 3 {
                c.stamp(b, &["..22222", "222"], &ramp);
            }
        }
        _ => match v {
            0 => c.stamp(a, &["..2222", "22....22", "00....00", "..0000"], &ramp),
            1 => c.stamp(a, &["..00", "00", ".00", "..0000"], &ramp),
            2 => c.stamp(b, &["...00000", "..00", "00....22"], &ramp),
            _ => {}
        },
    }
}

pub fn edge(c: &mut Canvas, row: usize, side: usize) {
    let ramp = GROUND[row];
    // Broad lobes of turf with a cut lip on the two down-sun banks.
    let lip = [
        6, 6, 9, 9, 8, 12, 12, 11, 6, 6, 4, 4, 7, 7, 10, 10, 8, 8, 5, 5, 7, 7, 6, 6,
    ];
    diamond(|p, u, w| {
        let (depth, along) = [(u, w), (47 - u, w), (w, u), (47 - w, u)][side];
        let width = lip[(along as usize / 2 + side * 5) % lip.len()];
        let width = if row < 2 || row == 9 {
            width
        } else {
            width / 2 + 2
        };
        if depth < width {
            let tone = if depth + 2 >= width && (side == 0 || side == 2) {
                0
            } else {
                1
            };
            c.dot(p, ramp[tone]);
        }
    });
}

pub fn prop(c: &mut Canvas, row: usize, v: usize) {
    match row {
        0 => oak(c, v),
        1 => birch(c, v),
        2 => pine(c, v),
        3 => snag(c, v),
        4 => boulder(c, v),
        5 => crystal(c, v),
        6 => pillar(c, v),
        7 => stump(c, v),
        8 => bush(c, v),
        9 => fern(c, v),
        10 => flowers(c, v),
        11 => grass(c, v),
        12 => mushrooms(c, v),
        13 => pebbles(c, v),
        14 => bones(c, v),
        _ => unreachable!(),
    }
    if row < 9 || row == 12 || row == 14 {
        c.outline(INK);
    }
}

// From roots to tip. Each joint gives the center and half-width of the wood.
fn limb(c: &mut Canvas, bark: Ramp, joints: &[(i32, i32, i32)]) {
    for pair in joints.windows(2) {
        let (x, y, r) = pair[0];
        let (u, w, s) = pair[1];
        for (i, color) in bark.into_iter().enumerate() {
            let end = |r: i32| [r, r / 3, -r + r / 3][i];
            c.poly(
                &[(x - r, y), (x + end(r), y), (u + end(s), w), (u - s, w)],
                color,
            );
        }
    }
}

fn roots(c: &mut Canvas, bark: Ramp, wide: bool) {
    let r = if wide { 6 } else { 4 };
    c.poly(
        &[
            (-r, -6),
            (r, -6),
            (r + 2, -2),
            (r + 6, 1),
            (r + 3, 2),
            (4, 1),
            (1, 4),
            (-2, 4),
            (-3, 1),
            (-r - 3, 2),
            (-r - 5, 1),
            (-r, -3),
        ],
        bark[0],
    );
    c.poly(
        &[
            (-r + 1, -7),
            (1, -7),
            (0, -3),
            (1, 2),
            (-2, 3),
            (-3, -2),
            (-r - 2, 1),
            (-r - 4, 1),
            (-r, -3),
        ],
        bark[1],
    );
    c.poly(
        &[
            (-r, -7),
            (-r + 1, -7),
            (-r + 1, -3),
            (-r - 3, 0),
            (-r - 1, -3),
        ],
        bark[2],
    );
    c.line((-2, -3), (-2, 2), bark[2]);
    c.line((r - 2, -3), (r + 2, 0), bark[1]);
}

// Chunky bunches of leaves, painted from the top of the tree to the bottom.
// A dark rim parts each bunch from the one behind it, and the light only
// reaches the bunches that face the upper left.
fn crown(c: &mut Canvas, leaves: Ramp, bunches: &[(i32, i32, usize)]) {
    let mut bunches = bunches.to_vec();
    bunches.sort_by_key(|&(x, y, _)| (y, x));
    let mut painted: Vec<(i32, i32, usize)> = Vec::new();
    for (x, y, size) in bunches {
        // Bunches that nearly coincide would only cut each other into slivers.
        if painted
            .iter()
            .any(|&(u, v, s)| s >= size && (x - u).abs() < 8 && (y - v).abs() < 7)
        {
            continue;
        }
        painted.push((x, y, size));
        bunch(c, leaves, (x, y + [5, 8, 10][size]), size, x > 8);
    }
}

fn bunch(c: &mut Canvas, [dark, mid, light]: Ramp, (x, y): Point, size: usize, shaded: bool) {
    let (w, h) = [(6, 5), (9, 7), (13, 9)][size];
    let leaves = [9, 11, 14][size];
    foliage(c, (x, y), (w, h), leaves, dark);
    foliage(c, (x - 1, y - 2), (w - 2, h - 2), leaves - 1, mid);
    if shaded {
        // Only the leaves on the rim still catch the sun.
        foliage(c, (x - w / 3, y - h + 3), (w / 2, 1), 6, light);
    } else {
        foliage(
            c,
            (x - w / 4, y - h / 2),
            (w * 2 / 3, h / 2),
            leaves - 4,
            light,
        );
        // Shaded gaps between the leaves of the sunny side.
        if size > 0 {
            for (u, v) in [(-w / 2, -1), (w / 5, -h / 2)] {
                c.line((x + u, y + v), (x + u + 2, y + v - 1), mid);
                c.line((x + u, y + v + 1), (x + u + 1, y + v + 1), mid);
            }
        }
    }
}

// An oval with a border of overlapping leaves. They hang: the tips are long
// and pointed at the bottom, short at the top where they are seen from above.
fn foliage(c: &mut Canvas, (x, y): Point, (w, h): Point, leaves: usize, color: Color) {
    let mut border = Vec::with_capacity(leaves * 2);
    for i in 0..leaves {
        let turn = |k: f32| (i as f32 + k) / leaves as f32 * std::f32::consts::TAU;
        for (k, tip) in [(0., -1.), (0.35, 1.)] {
            let (s, cos) = turn(k).sin_cos();
            let reach = tip * if s > 0. { 1.3 } else { 0.6 };
            border.push((
                x + ((w as f32 + reach) * cos).round() as i32,
                y + ((h as f32 + reach) * s).round() as i32,
            ));
        }
    }
    c.poly(&border, color);
}

#[rustfmt::skip]
fn oak(c: &mut Canvas, v: usize) {
    let (trunk, fork, sprays): (&[_], &[_], &[_]) = match v {
        0 => (
            &[ (0,-3,6),(-2,-13,5),(2,-24,5),(0,-37,4) ],
            &[ (-2,-14,3),(-12,-21,3),(-16,-32,2) ],
            &[(3,-42,2),(-18,-45,1),(16,-49,2),(-20,-36,1),(17,-34,1),
              (0,-38,2),(-10,-51,2),(8,-54,2),(-1,-64,2),(-15,-56,1),(-9,-61,0)],
        ),
        1 => (
            &[(0,-3,6),(4,-12,5),(2,-24,4),(-6,-33,3)],
            &[(4,-15,3),(15,-23,2),(18,-30,2)],
            &[(5,-41,2),(-13,-49,2),(21,-32,1),(-20,-36,1),(-8,-33,2),
              (5,-49,2),(19,-37,0),(-19,-50,1),(-12,-61,2),(7,-56,0)],
        ),
        2 => (
            &[(0,-3,6),(-3,-13,5),(-1,-20,4),(12,-32,3)],
            &[(-3,-10,3),(-14,-18,3),(-21,-32,2)],
            &[(-13,-42,2),(12,-40,2),(-21,-33,1),(-12,-30,0),(21,-36,1),
              (5,-35,1),(-21,-45,1),(-9,-47,1),(18,-50,2),(9,-60,2)],
        ),
        _ => (
            &[(0,-3,6),(-4,-15,5),(1,-25,4),(-2,-39,4)],
            &[(-3,-16,3),(10,-20,3),(17,-31,2)],
            &[(-9,-46,2),(13,-45,2),(19,-33,1),(7,-37,1),(-18,-36,1),
              (-4,-41,2),(17,-50,1),(-15,-54,1),(5,-56,2),(-5,-67,2),(8,-62,0)],
        ),
    };
    limb(c,BARK,fork);
    limb(c,BARK,trunk);
    roots(c,BARK,true);
    let x = trunk[1].0;
    c.stamp((x-3,-15), &["..22.",".2100","21000","21000","11000",".1101","..11"], &BARK);
    crown(c,LEAF,sprays);
    let fruit = [(-17,-27),(-10,-19),(21,-25),(15,-23)][v];
    c.stamp(fruit,&["..11.1","..1.11","00001","1111000","1221111","1110121",".00.111",".....00"],&GOLD_LEAF);
    c.stamp((x-2,-12),&[".00","000","000",".00"],&[INK]);
}

#[rustfmt::skip]
fn birch(c: &mut Canvas, v: usize) {
    let (bend,arm,sprays): (i32,i32,&[_]) = match v {
        0 => (-3,1,&[(0,-35,2),(14,-25,1),(-13,-33,1),(-5,-30,1),
                      (8,-40,1),(-4,-51,2),(5,-45,0)]),
        1 => (3,-1,&[(-6,-33,1),(11,-30,1),(-13,-25,1),(4,-39,2),
                      (-12,-37,1),(10,-45,1),(-6,-49,1)]),
        2 => (2,1,&[(-7,-32,2),(15,-24,0),(14,-30,1),(-12,-28,1),
                      (2,-42,2),(-9,-50,1),(7,-46,0)]),
        _ => (-2,-1,&[(7,-32,2),(-14,-24,0),(-12,-32,1),(13,-35,1),
                       (-2,-41,2),(6,-51,1),(-10,-46,0)]),
    };
    limb(c,WHITE_BARK,&[(bend,-10,2),(arm*10,-15,1),(arm*13,-23,1)]);
    limb(c,WHITE_BARK,&[(0,0,3),(bend,-11,3),(bend,-20,2),(-bend,-30,2)]);
    roots(c,WHITE_BARK,false);
    for (x,y) in [(bend-3,-13),(bend,-9),(-3,-5),(bend,-17)] {
        c.rect((x,y),3,1,WHITE_BARK[0]);
    }
    crown(c,if v<2 { GOLD_LEAF } else { LEAF },sprays);
}

#[rustfmt::skip]
fn pine(c: &mut Canvas, v: usize) {
    let tiers: &[(i32,i32,i32)] = match v {
        0 => &[(0,-40,21),(-2,-52,17),(1,-64,13),(0,-75,8)],
        1 => &[(0,-36,18),(3,-50,15),(4,-65,9)],
        2 => &[(0,-42,24),(1,-51,21),(-2,-63,17),(-3,-74,12),(-3,-85,8)],
        _ => &[(0,-32,14),(-1,-43,11),(-3,-55,7)],
    };
    limb(c,BARK,&[(0,0,4),(0,-24,3)]);
    roots(c,BARK,false);
    for &(x,y,r) in tiers {
        let h = 12+r/2;
        let shape = |points: &[(i32,i32)]| points.iter().map(|&(i,j)| (x+i,y+j)).collect::<Vec<_>>();
        c.poly(&shape(&[(0,0),(r/2,h/2),(r-3,h-6),(r,h-4),(r-4,h-4),(r,h+1),
          (r/2,h),(r/2+1,h+3),(3,h+2),(0,h+5),(-4,h+2),(-r+3,h+1),(-r+5,h-2),
          (-r,h-3),(-r/2,h/2)]),PINE[0]);
        c.poly(&shape(&[(0,0),(r/2,h/2),(r-1,h-4),(r/2,h-5),(r/2+2,h-2),
          (3,h-5),(0,h),(-3,h-4),(-r+4,h-1),(-r+6,h-6),(-r,h-3),(-r/2,h/2)]),PINE[1]);
        c.poly(&shape(&[(0,0),(1,5),(-1,h/2),(-4,h/2+3),(-4,h/2),
            (-r+3,h-6),(-r/2,h/2-2)]),PINE[2]);
        if r>10 {
            c.stamp((x-5,y+h-9), &["..22","..222..11",".2221..11",".221111111","2211111011",
                "11111000111","11011000011","1000100..00","...000"], &PINE);
            c.stamp((x-r/2-4,y+h-7), &["....222","...2222",".22211","221111","111001","110001","10000","00"], &PINE);
            c.stamp((x+r/2-1,y+h-9), &[".11",".1111","111111","1101111","10001111","00.0011","....000"],&PINE);
        }
    }
}

#[rustfmt::skip]
fn snag(c: &mut Canvas, v: usize) {
    let (trunk, left, right): (&[_], &[_], &[_]) = match v {
        0 => (&[(0,0,4),(-3,-16,4),(3,-30,3),(1,-41,2),(3,-45,1)],
              &[(-2,-18,3),(-13,-24,2),(-12,-31,1),(-16,-35,0)],
              &[(3,-29,2),(11,-33,1),(13,-39,0)]),
        1 => (&[(0,0,4),(3,-13,3),(-6,-29,3),(-6,-42,1),(-9,-45,0)],
              &[(-6,-28,2),(-13,-33,1),(-15,-39,0)],
              &[(2,-17,2),(12,-21,2),(11,-30,1),(15,-34,0)]),
        2 => (&[(0,0,4),(-3,-19,3),(-1,-28,3),(-9,-40,2)],
              &[(-2,-22,2),(-12,-27,1),(-15,-34,0)],
              &[(-1,-28,2),(7,-34,2),(9,-43,1)]),
        _ => (&[(0,0,4),(5,-16,4),(3,-35,3),(8,-43,1)],
              &[(5,-19,3),(-9,-23,2),(-13,-31,2),(-20,-36,0)],
              &[(4,-24,2),(11,-28,1),(13,-32,0)]),
    };
    for part in [left,right,trunk] {
        limb(c,CINDER,part);
    }
    let (x,y,_) = left[1];
    limb(c,CINDER,&[(x,y,1),(x-5,y-2,1),(x-6,y-6,0)]);
    let (x,y,_) = trunk[2];
    limb(c,CINDER,&[(x,y,1),(x-5,y-4,1),(x-5,y-9,0)]);
    roots(c,CINDER,false);
}

fn boulder(c: &mut Canvas, v: usize) {
    let stone = if v == 3 { CINDER } else { ROCK };
    let rocks: &[_] = match v {
        0 => &[(-1, 6, 16, 22), (10, 8, 6, 9)],
        1 => &[(5, 5, 11, 28), (-8, 8, 10, 19)],
        2 => &[(-6, 4, 12, 28), (8, 6, 10, 21), (0, 9, 7, 10)],
        _ => &[(-6, 3, 9, 20), (3, 7, 12, 29), (-10, 8, 6, 11)],
    };
    for &(x, y, r, h) in rocks {
        let t = y - h;
        let a = x - r;
        let b = x + r;
        c.poly(
            &[
                (a, y - 4),
                (a + 2, t + 6),
                (x - 3, t),
                (b - 5, t + 1),
                (b, t + 7),
                (b, y - 4),
                (x, y),
            ],
            stone[0],
        );
        c.poly(
            &[
                (a, y - 4),
                (a + 2, t + 6),
                (x - 3, t),
                (b - 5, t + 1),
                (x + 3, t + 8),
                (x + 1, y - 4),
                (x - 5, y - 2),
            ],
            stone[1],
        );
        c.poly(
            &[
                (a + 2, t + 6),
                (x - 3, t),
                (b - 5, t + 1),
                (x, t + 5),
                (a + 4, t + 6),
                (a + 1, t + 10),
            ],
            stone[2],
        );
        c.line((x + 3, t + 8), (b - 3, t + 5), stone[1]);
    }
    if v == 0 || v == 2 {
        c.stamp(
            (-11, if v == 0 { -15 } else { -23 }),
            &[
                "....222222..22",
                "..222111122211",
                "1111100011111",
                "11000..01100",
                "00......10",
            ],
            &LEAF,
        );
    }
}

fn crystal(c: &mut Canvas, v: usize) {
    let shards: &[_] = match v {
        0 => &[
            (2, 0, 9, -18, 4),
            (0, 2, -3, -30, 6),
            (-6, 4, -12, -12, 3),
            (5, 5, 6, -9, 4),
        ],
        1 => &[(-4, 0, -8, -24, 5), (2, 2, 7, -30, 5), (-1, 4, 0, -13, 4)],
        2 => &[
            (0, -1, 0, -29, 6),
            (-5, 3, -11, -20, 4),
            (5, 3, 12, -16, 3),
            (-1, 5, 3, -8, 3),
        ],
        _ => &[(-3, 1, -10, -15, 4), (4, 1, 10, -10, 3), (1, 4, 5, -29, 6)],
    };
    for &(x, y, u, t, r) in shards {
        c.poly(
            &[
                (x - r, y - 3),
                (u - r, t + 7),
                (u, t),
                (u + r, t + 6),
                (x + r, y - 2),
                (x, y),
            ],
            CRYSTAL[0],
        );
        c.poly(
            &[
                (x - r, y - 3),
                (u - r, t + 7),
                (u, t),
                (u + r, t + 6),
                (u, t + 9),
                (x, y - 2),
            ],
            CRYSTAL[1],
        );
        c.poly(
            &[
                (u - r, t + 7),
                (u, t),
                (u, t + 9),
                (u - r + 2, t + 8),
                (x - r, y - 5),
            ],
            CRYSTAL[2],
        );
        c.line((u + 2, t + 4), (u + r, t + 6), CRYSTAL[2]);
    }
}

fn pillar(c: &mut Canvas, v: usize) {
    let slab = |c: &mut Canvas, y, r: i32, h| {
        c.poly(
            &[(-r, y - h), (r, y - h), (r, y), (0, y + r / 2), (-r, y)],
            ROCK[0],
        );
        c.poly(&[(-r, y - h), (0, y - h), (0, y + r / 2), (-r, y)], ROCK[1]);
        c.poly(
            &[
                (-r, y - h),
                (0, y - h - r / 2),
                (r, y - h),
                (0, y - h + r / 2),
            ],
            ROCK[2],
        );
    };
    slab(c, 0, 13, 4);
    slab(c, -4, 10, 3);
    let y = [-40, -34, -50, -21][v];
    for bottom in (y..-5).rev().step_by(8) {
        c.oval((0, bottom), 7, 3, ROCK[0]);
        c.rect((-7, bottom - 7), 15, 7, ROCK[0]);
        c.rect((-7, bottom - 7), 10, 7, ROCK[1]);
        c.rect((-6, bottom - 7), 2, 7, ROCK[2]);
        c.rect((-1, bottom - 7), 2, 7, ROCK[0]);
        c.oval((0, bottom - 7), 7, 3, ROCK[2]);
    }
    if v.is_multiple_of(2) {
        slab(c, y + 3, 10, 4);
        slab(c, y - 1, 12, 5);
        c.stamp(
            (-5, y + 2),
            &[
                "....00",
                "...0110",
                "..012210",
                ".01222210",
                "..011110",
                "...0110",
                "....00",
            ],
            &if v == 2 { CRYSTAL } else { GOLD },
        );
    } else {
        c.poly(
            &[(-7, y + 3), (-6, y - 4), (0, y), (5, y - 3), (6, y + 3)],
            ROCK[2],
        );
    }
    if v != 2 {
        crown(c, LEAF, &[(-6, y - 6, 0)]);
        for j in 0..[2, 4, 0, 1][v] {
            c.stamp(
                (-9 + j % 2 * 3, y + 1 + 4 * j),
                &["221111", "211010", "11000", ".100", "..0"],
                &LEAF,
            );
        }
    }
}

fn stump(c: &mut Canvas, v: usize) {
    let (x, y) = [(0, -12), (-2, -14), (2, -11), (0, -13)][v];
    limb(c, BARK, &[(0, 1, 6), (x, y, 6)]);
    roots(c, BARK, false);
    c.oval((x, y), 6, 3, BARK[2]);
    c.oval((x, y), 4, 2, BARK[1]);
    c.oval((x, y), 2, 1, BARK[if v == 3 { 0 } else { 2 }]);
    match v {
        0 => c.stamp(
            (2, -17),
            &[".....2222", "22..2221", "1111111", "...110", "...00"],
            &LEAF,
        ),
        1 => limb(c, BARK, &[(4, -5, 2), (9, -11, 1)]),
        2 => c.stamp(
            (-10, -9),
            &["..2222", ".211111", "1111111", "0000000", "..22", "..22"],
            &RED,
        ),
        _ => c.oval((x, y), 5, 2, BARK[0]),
    }
}

fn bush(c: &mut Canvas, v: usize) {
    let bunches: &[_] = match v {
        0 => &[(-6, -9, 0), (6, -8, 0), (0, -14, 1)],
        1 => &[(4, -13, 1), (-7, -8, 0)],
        2 => &[(-4, -15, 1), (7, -9, 0), (-2, -7, 0)],
        _ => &[(-6, -11, 0), (6, -12, 0), (0, -7, 0)],
    };
    crown(c, [LEAF, PINE, LEAF, GOLD_LEAF][v], bunches);
    if v < 2 {
        for (x, y) in [(-6, -4), (1, -9), (6, -5)] {
            c.stamp((x, y), &[".22.", "2111", "1110", ".00"], &[RED, PETAL][v]);
        }
    }
}

fn fern(c: &mut Canvas, v: usize) {
    let fronds: &[_] = match v {
        0 => &[(-12, -7), (-6, -12), (4, -14), (12, -7), (-9, -2), (7, -2)],
        1 => &[(-7, -11), (1, -14), (7, -8), (-10, -3), (10, -2)],
        2 => &[(-11, -9), (-3, -8), (8, -13), (12, -6), (-7, -1)],
        _ => &[(-11, -5), (9, -10), (-5, -13), (4, -7), (11, -1)],
    };
    for &(x, y) in fronds {
        let s = i32::signum(x);
        c.poly(
            &[
                (0, 1),
                (x / 2 - s, y + 1),
                (x, y + 3),
                (x - s, y + 5),
                (x / 2, y + 4),
                (s, 1),
            ],
            LEAF[0],
        );
        c.poly(
            &[
                (0, 0),
                (x / 2 - s, y),
                (x - s, y + 1),
                (x, y + 4),
                (x / 2 + s, y + 2),
                (s, 0),
            ],
            LEAF[1],
        );
        c.line((x - s, y + 1), (x / 2 - s, y), LEAF[2]);
        c.line((x / 2 - s, y), (x / 3, y / 2), LEAF[2]);
        c.line((x / 3, y / 2), (x / 3 + 3 * s, y / 2), LEAF[1]);
    }
}

fn grass(c: &mut Canvas, v: usize) {
    let tips: &[_] = match v {
        0 => &[(-6, -6), (-3, -9), (1, -6), (6, -7)],
        1 => &[(-7, -8), (0, -11), (5, -9), (8, -4)],
        2 => &[(-7, -4), (-4, -7), (3, -5)],
        _ => &[(-4, -5), (0, -7), (6, -10), (7, -4)],
    };
    c.oval((0, 1), 5, 1, LEAF[0]);
    for &(x, y) in tips {
        c.poly(
            &[(x / 2 - 1, 1), (x - 1, y), (x + 1, y + 2), (x / 2 + 1, 1)],
            LEAF[1],
        );
        c.line((x - 1, y), (x * 3 / 4, y / 2), LEAF[2]);
    }
}

fn flowers(c: &mut Canvas, v: usize) {
    let heads: &[_] = match v {
        0 => &[(-7, -5), (0, -10), (7, -6), (1, -2)],
        1 => &[(-8, -8), (0, -6), (8, -9)],
        2 => &[(-5, -8), (3, -11), (6, -4), (-2, -3)],
        _ => &[(-4, -10), (4, -6), (-4, -3)],
    };
    for &(x, y) in heads {
        c.line((x, y), (x / 2, 3), LEAF[0]);
        c.stamp(
            (x / 2 - 3, 0),
            &["22..222", "111211", ".11000", "..00"],
            &LEAF,
        );
    }
    for &(x, y) in heads {
        let [a, b, d] = [PETAL, HOLY, VIOLET, RED][v];
        c.stamp(
            (x - 3, y - 2),
            &["..22", "221122", "213311", ".1111", ".0110", "..00"],
            &[a, b, d, GOLD[2]],
        );
    }
}

fn mushrooms(c: &mut Canvas, v: usize) {
    let caps: &[_] = match v {
        0 => &[(-4, -7, 5), (5, -3, 3)],
        1 => &[(3, -7, 4), (-5, -4, 3), (0, 0, 2)],
        2 => &[(0, -6, 6)],
        _ => &[(4, -8, 4), (-4, -5, 4), (3, 0, 2)],
    };
    let cap = [RED, GOLD, VIOLET, RED][v];
    for &(x, y, r) in caps {
        c.rect((x - 2, y + 1), 5, r + 4, BONE[1]);
        c.rect((x - 1, y + 2), 2, r + 1, BONE[2]);
        c.oval((x, y), r, r - 1, cap[0]);
        c.oval((x, y - 1), r, r - 1, cap[1]);
        c.oval((x - 1, y - r + 1), r / 2, 1, cap[2]);
        c.rect((x - 2, y - 2), 2, 2, BONE[2]);
        if r >= 4 {
            c.rect((x + 2, y - 1), 2, 2, BONE[1]);
        }
    }
}

fn pebbles(c: &mut Canvas, v: usize) {
    let stones: &[_] = match v {
        0 => &[(-8, -2, 4), (0, 2, 3), (7, -1, 2)],
        1 => &[(5, -2, 5), (-6, 1, 3)],
        2 => &[(-10, 0, 2), (-3, -3, 3), (4, 1, 4), (10, -2, 2)],
        _ => &[(-4, -1, 6), (5, -4, 2), (7, 3, 3)],
    };
    for &(x, y, r) in stones {
        c.oval((x, y), r, r / 2, ROCK[0]);
        c.oval((x - 1, y - 1), r - 1, r / 2, ROCK[1]);
        c.rect((x - r + 1, y - r / 2 - 1), r, 1, ROCK[2]);
    }
}

fn bones(c: &mut Canvas, v: usize) {
    let (x, y) = [(2, -4), (-8, -6), (-10, -5), (1, -7)][v];
    if v.is_multiple_of(2) {
        for i in 0..3 {
            let j = if v == 0 { -10 + 4 * i } else { 4 * i };
            c.stamp(
                (j, -13 + i),
                &[
                    "..22", ".221", ".21", "21", "21", "21", "110", ".110", "..11", "..00",
                ],
                &BONE,
            );
        }
    }
    c.stamp(
        (-8, 1),
        &[
            ".22........22",
            "22222222222222",
            ".111111111111",
            "11.........11",
        ],
        &BONE,
    );
    c.stamp(
        (x, y),
        &[
            "..22222",
            ".2222221",
            "222222211",
            "113313311",
            "113313310",
            ".1111110",
            "..11110",
            "..01010",
        ],
        &[BONE[0], BONE[1], BONE[2], INK],
    );
}

pub fn chest(c: &mut Canvas, _: usize, v: usize) {
    let y = [-19, -22, -25, -28, -27][v];
    // Lid pivots up behind the fixed lip. The red lining gives way to light.
    c.rect((-13, y + 3), 27, -y - 5, LEATHER[0]);
    c.rect((-11, y + 1), 23, 9, LEATHER[1]);
    c.rect((-9, y), 19, 3, LEATHER[2]);
    c.rect((-8, y + 5), 17, 1, LEATHER[0]);
    c.rect((-8, y + 6), 11, 1, LEATHER[2]);
    for x in [-12, 8] {
        c.rect((x, y + 2), 5, 9, GOLD[0]);
        c.rect((x, y + 1), 4, 8, GOLD[1]);
        c.rect((x + 1, y), 3, 3, GOLD[2]);
    }
    if v > 0 {
        c.rect((-11, y + 5), 23, -y - 9, GOLD[0]);
        c.rect((-10, y + 6), 21, -y - 10, LEATHER[0]);
        let light = [0, 2, 4, 9, 6][v];
        for x in [-7, 0, 7] {
            let h = light + if x == 0 { 2 } else { 0 };
            c.poly(
                &[
                    (x - 2, -6),
                    (x - 4, -6 - h),
                    (x, -4 - h),
                    (x + 3, -6 - h),
                    (x + 2, -6),
                ],
                GOLD[1],
            );
        }
        c.oval((0, -8), 11, light / 2, GOLD[2]);
        if v > 1 {
            for (x, t) in [(-7, y + 5), (2, y - 1), (9, y + 8)] {
                c.stamp(
                    (x - 2, t),
                    &["..2", "..2", ".222", "22222", ".222", "..2", "..2"],
                    &GOLD,
                );
            }
        }
    }
    c.rect((-13, -5), 27, 11, LEATHER[0]);
    c.rect((-12, -4), 25, 8, LEATHER[1]);
    c.rect((-11, -2), 23, 1, LEATHER[2]);
    c.rect((-11, 1), 23, 1, LEATHER[0]);
    for x in [-13, 9] {
        c.rect((x, -5), 5, 12, GOLD[0]);
        c.rect((x, -4), 3, 9, GOLD[1]);
        c.rect((x, -4), 2, 3, GOLD[2]);
    }
    c.rect((-13, -7), 27, 2, GOLD[1]);
    c.rect((-13, -7), 18, 1, GOLD[2]);
    c.stamp(
        (-4, -9),
        &[
            "..00000",
            ".0222110",
            "022111110",
            "021133110",
            "011133110",
            "011133110",
            ".0111110",
            "..00000",
        ],
        &[GOLD[0], GOLD[1], GOLD[2], INK],
    );
    c.outline(INK);
}

pub fn shadow(c: &mut Canvas, _: usize, _: usize) {
    let (w, h) = c.image.dimensions();
    let [r, g, b] = INK;
    for (x, y, p) in c.image.enumerate_pixels_mut() {
        let dx = (2 * x + 1).abs_diff(w) * h;
        let dy = (2 * y + 1).abs_diff(h) * w;
        if dx * dx + dy * dy <= (w * h).pow(2) {
            *p = image::Rgba([r, g, b, 95]);
        }
    }
}

// Round wall from a height up, both measured from the ground, closed above.
fn drum(c: &mut Canvas, low: i32, high: i32, r: i32) {
    let dip = r / 2;
    for (tone, from, to) in [(0, -r, r), (1, -r, r / 4), (2, -r + 2, -r / 2)] {
        // The front of the wall bulges down like the oval it stands on.
        for x in from..=to {
            let part = x as f32 / (r as f32 + 0.5);
            let sag = (dip as f32 * (1.0 - part * part).sqrt()).round() as i32;
            c.line((x, high + sag), (x, low + sag), ROCK[tone]);
        }
    }
    c.oval((0, high), r, dip, ROCK[2]);
}

// Joints between the stones, staggered row by row.
fn courses(c: &mut Canvas, low: i32, high: i32, r: i32) {
    for (row, y) in (high + 7..low).step_by(8).enumerate() {
        for x in -r + 1..r {
            let part = x as f32 / (r as f32 + 0.5);
            let sag = (r as f32 / 2.0 * (1.0 - part * part).sqrt()).round() as i32;
            let tone = if x > r / 4 { INK } else { ROCK[0] };
            c.dot((x, y + sag), tone);
            if (x + r + row as i32 * 5) % 10 == 0 {
                c.line((x, y + sag), (x, y + sag - 6), tone);
            }
        }
    }
}

/// A tower with a crystal of the color of its owner: nobody, blue, red.
pub fn tower(c: &mut Canvas, _: usize, v: usize) {
    let light = [BONE, BLUE, RED][v];
    drum(c, 0, -6, 34);
    drum(c, -6, -12, 28);
    drum(c, -12, -74, 19);
    courses(c, -13, -74, 19);
    // Two bands and a door of light, to be read from far away.
    for y in [-68, -28] {
        for x in -19..=19_i32 {
            let sag = (9.5 * (1.0 - (x as f32 / 19.5).powi(2)).sqrt()).round() as i32;
            let tone = if x < -9 { 2 } else { usize::from(x < 6) };
            c.line((x, y + sag), (x, y + sag + 3), light[tone]);
        }
    }
    c.stamp(
        (-6, -23),
        &[
            "...0000",
            "..011110",
            ".01122110",
            "0112222110",
            "0112222110",
            "0112222110",
            "0112222110",
            "0112222110",
            "0111221110",
        ],
        &[INK, light[0], light[1]],
    );
    drum(c, -74, -82, 25);
    c.oval((0, -82), 19, 8, ROCK[0]);
    // Teeth from the back to the front, the crystal between them.
    let tooth = |c: &mut Canvas, x: i32, y: i32| {
        c.rect((x - 4, y - 9), 8, 11, ROCK[0]);
        c.rect((x - 4, y - 9), 5, 11, ROCK[1]);
        c.rect((x - 4, y - 10), 8, 3, ROCK[2]);
    };
    for (x, y) in [(-9, -91), (9, -91), (-21, -86), (21, -86)] {
        tooth(c, x, y);
    }
    let (top, side, low) = (-124, -101, -84);
    c.poly(&[(0, top), (10, side), (0, low), (-10, side)], light[0]);
    c.poly(&[(0, top), (3, side + 4), (0, low), (-10, side)], light[1]);
    c.poly(&[(0, top), (-3, side + 3), (-10, side)], light[2]);
    c.line((0, top), (3, side + 4), light[2]);
    for (x, y) in [(-17, -76), (17, -76), (0, -71)] {
        tooth(c, x, y);
    }
    c.outline(INK);
}

/// The flag of a team on its pole.
pub fn flag(c: &mut Canvas, _: usize, v: usize) {
    let cloth = [BLUE, RED][v];
    c.oval((0, 0), 11, 5, ROCK[0]);
    c.oval((0, -2), 11, 5, ROCK[1]);
    c.oval((-1, -3), 8, 3, ROCK[2]);
    c.rect((-2, -80), 4, 78, BARK[0]);
    c.rect((-2, -80), 2, 78, BARK[2]);
    // Cloth in three folds that hang lower away from the pole.
    let fold = |c: &mut Canvas, x: i32, y: i32, w: i32, drop: i32, tone: usize| {
        c.poly(
            &[
                (x, y),
                (x + w, y + drop),
                (x + w, y + drop + 30),
                (x, y + 30),
            ],
            cloth[tone],
        );
        c.poly(
            &[
                (x, y + 26),
                (x + w, y + drop + 26),
                (x + w, y + drop + 30),
                (x, y + 30),
            ],
            GOLD[tone],
        );
    };
    fold(c, 2, -78, 14, 5, 1);
    fold(c, 16, -73, 10, -3, 0);
    fold(c, 26, -76, 14, 6, 1);
    c.line((4, -76), (14, -73), cloth[2]);
    c.line((4, -75), (14, -72), cloth[2]);
    c.line((28, -74), (38, -70), cloth[2]);
    // A swallow tail.
    c.poly(
        &[(40, -70), (47, -66), (41, -55), (47, -42), (40, -40)],
        cloth[1],
    );
    c.stamp(
        (6, -65),
        &[
            "...11", "..1111", ".111111", "11111111", ".111111", "..1111", "...11",
        ],
        &[GOLD[1], GOLD[2]],
    );
    c.oval((0, -83), 3, 3, GOLD[1]);
    c.rect((-2, -85), 2, 2, GOLD[2]);
    c.outline(INK);
}

/// Rock that hangs under the edge of the island, aligned with the tile above
/// it. Sides: bottom left, bottom right, which is in the shade.
pub fn cliff(c: &mut Canvas, side: usize, v: usize) {
    // Lengths of the teeth: the same at both ends, so that pictures join.
    let teeth = [
        [22, 27, 33, 30, 25, 22],
        [22, 25, 28, 36, 31, 22],
        [22, 31, 38, 33, 27, 22],
        [22, 24, 30, 26, 29, 22],
    ][v];
    let [dark, mid, light] = if side == 0 {
        ROCK
    } else {
        [INK, ROCK[0], ROCK[1]]
    };
    for step in 0..24 {
        let (x, top) = if side == 0 {
            (step, 11 + step / 2)
        } else {
            (47 - step, 11 + step / 2)
        };
        let tooth = step / 4;
        let within = step % 4;
        let length = teeth[tooth as usize] - [2, 0, 0, 2][within as usize];
        c.line((x, top), (x, top + length), mid);
        // Broad facets, lit on one side and dark towards the tips.
        if tooth % 2 == v as i32 % 2 && within < 3 {
            let lit = 6 + (tooth * 7 + v as i32 * 5) % 9;
            c.line((x, top + 4), (x, top + 4 + lit), light);
        }
        let tip = length * 3 / 5 + (tooth + v as i32) % 3 * 2;
        c.line((x, top + tip), (x, top + length), dark);
        c.line((x, top + length), (x, top + length + 1), INK);
        // Turf hangs over the lip.
        let turf = [3, 5, 4, 6][((tooth + v as i32) % 4) as usize];
        c.line((x, top), (x, top + turf), GRASS_SKY[usize::from(side == 0)]);
        c.dot((x, top + turf), GRASS_SKY[0]);
    }
}

/// Pixels of each step in height, as in the game.
const STEP: i32 = 12;
/// First row below the bottom sides of a tile, in a column of its left half.
const fn below(x: i32) -> i32 {
    13 + (x - 1) / 2
}

/// The colors of a wall on one of its two sides: the right one is in the shade.
const fn shaded([dark, mid, light]: Ramp, side: usize) -> Ramp {
    if side == 0 {
        [dark, mid, light]
    } else {
        [INK, dark, mid]
    }
}

/// Face of the high ground, two steps tall, aligned with the tile above it.
/// Rows: for each zone, the bottom left side and the bottom right one.
pub fn wall(c: &mut Canvas, row: usize, v: usize) {
    let (zone, side) = (row / 2, row % 2);
    let (rock, turf) = [
        (ROCK, GRASS_MEADOW),
        (ROCK, GRASS_FOREST),
        (ROCK, GROUND_ROCKS),
        (CINDER, GROUND_ASH),
    ][zone];
    let [dark, mid, light] = shaded(rock, side);
    let turf = [turf[0], turf[usize::from(side == 0)]];
    // Rocks side by side, each one split in two at some height.
    let rocks: &[(i32, i32, i32)] = [
        &[(0, 8, 14), (8, 15, 10), (15, 24, 16)] as &[_],
        &[(0, 6, 10), (6, 16, 15), (16, 24, 11)],
        &[(0, 10, 12), (10, 18, 17), (18, 24, 9)],
        &[(0, 7, 16), (7, 17, 11), (17, 24, 14)],
    ][v];
    for &(left, right, split) in rocks {
        for x in left..right {
            let top = below(x);
            let column = if side == 0 { x } else { 47 - x };
            let mut put = |down: i32, color| c.dot((column, top + down), color);
            let is_lit = x < left + (right - left) / 2;
            for down in 0..2 * STEP {
                let (start, end) = if down < split {
                    (3, split)
                } else {
                    (split, 2 * STEP)
                };
                let is_gap = x == right - 1 || down == end - 1;
                let color = if is_gap || down > 2 * STEP - 3 {
                    dark
                } else if down < start + 2 || is_lit && down < start + (end - start) * 2 / 3 {
                    light
                } else {
                    mid
                };
                put(down, color);
            }
            // Turf hangs over the lip.
            let hang = [3, 3, 5, 5, 4, 2, 2, 4, 6, 6, 5, 3][((x / 2 + v as i32 * 5) % 12) as usize];
            for down in -1..hang {
                put(down, turf[1]);
            }
            put(hang, turf[0]);
        }
    }
}

/// Masonry one step tall, under the sides of the stairs.
pub fn low_wall(c: &mut Canvas, side: usize, v: usize) {
    let [dark, mid, light] = shaded(ROCK, side);
    for x in 0..24 {
        let column = if side == 0 { x } else { 47 - x };
        for down in -1..STEP {
            let row = (down + 1) / 6;
            let joint = (x + row * 5 + v as i32 * 3) % 11 == 0;
            let color = match (down + 1) % 6 {
                _ if joint => dark,
                5 => dark,
                0 => light,
                _ => mid,
            };
            c.dot((column, below(x) + down), color);
        }
    }
}

/// A tile that climbs one step, in three smaller ones. It goes down to the
/// right, or to the left. The anchor is the corner of the picture of the tile
/// at the bottom.
pub fn stairs(c: &mut Canvas, slope: usize, v: usize) {
    const TREADS: i32 = 3;
    const RISE: i32 = STEP / TREADS;
    // Where a point is drawn: along the stairs and across, up to 24 for a whole
    // tile, then its height.
    let point = |along: i32, across: i32, height: i32| -> Point {
        let x = along - across;
        let x = if slope == 0 { 24 + x } else { 24 - x };
        (x.min(47), (along + across) / 2 - height)
    };
    let front = shaded(ROCK, 1 - slope);
    let flank = shaded(ROCK, slope);
    // From the ground above to the first step.
    c.poly(
        &[
            point(0, 0, STEP),
            point(0, 24, STEP),
            point(0, 24, STEP - RISE / 2),
            point(0, 0, STEP - RISE / 2),
        ],
        front[1],
    );
    for tread in 0..TREADS {
        let (from, to) = (tread * 24 / TREADS, (tread + 1) * 24 / TREADS);
        let height = STEP - RISE / 2 - tread * RISE;
        let mut quad = |a: Point, b: Point, c_: Point, d: Point, color| {
            c.poly(&[a, b, c_, d], color);
        };
        // The side, down to the ground.
        quad(
            point(from, 24, height),
            point(to, 24, height),
            point(to, 24, 0),
            point(from, 24, 0),
            flank[1],
        );
        quad(
            point(to, 0, height),
            point(to, 24, height),
            point(to, 24, height - RISE),
            point(to, 0, height - RISE),
            front[1],
        );
        quad(
            point(from, 0, height),
            point(to, 0, height),
            point(to, 24, height),
            point(from, 24, height),
            ROCK[2],
        );
        // Worn edge and the shade of the step behind.
        c.line(point(to, 0, height), point(to, 24, height), BONE[2]);
        c.line(point(from, 0, height), point(from, 24, height), ROCK[1]);
        // Cracks and moss.
        let across = [5, 17, 11, 20][v] - tread * 3;
        let (x, y) = point(from + 4, across, height);
        c.line((x, y), (x + 2, y + 1), ROCK[1]);
        if v as i32 == tread {
            c.rect(point(to - 2, 21, height), 3, 2, LEAF[1]);
        }
    }
}

/// Shade on the ground at the foot of a wall: along the top right side of the
/// tile, or along the top left one.
pub fn wall_shadow(c: &mut Canvas, side: usize, _: usize) {
    diamond(|p, u, w| {
        let distance = [w, u][side];
        let alpha = match distance {
            ..8 => 90,
            8..16 => 60,
            16..24 => 30,
            _ => return,
        };
        c.alpha(p, INK, alpha);
    });
}

/// Edge of the high ground on its top right side or on its top left one, where
/// the wall below cannot be seen: a dark line, then grass in full light.
pub fn ridge(c: &mut Canvas, side: usize, _: usize) {
    diamond(|p, u, w| match [w, u][side] {
        ..3 => c.alpha(p, INK, 190),
        3..7 => c.alpha(p, BONE[2], 70),
        _ => {}
    });
}

/// Seen from the island, beyond its edge.
pub fn cloud(c: &mut Canvas, _: usize, v: usize) {
    let puffs: &[_] = match v {
        0 => &[
            (-62, 8, 24),
            (-30, -2, 28),
            (8, -8, 32),
            (44, 2, 26),
            (70, 10, 17),
        ],
        1 => &[
            (-66, 10, 18),
            (-40, 0, 26),
            (-4, -4, 28),
            (30, 4, 24),
            (62, 9, 22),
        ],
        2 => &[(-58, 6, 26), (-20, -8, 30), (22, 0, 28), (58, 8, 24)],
        _ => &[
            (-68, 11, 16),
            (-44, 5, 22),
            (-10, -6, 32),
            (32, -2, 28),
            (66, 9, 20),
        ],
    };
    for (tone, rise, less) in [(0, 0, 0), (1, 5, 3), (2, 9, 9)] {
        for &(x, y, r) in puffs {
            c.oval(
                (x - less / 2, y - rise + 6),
                r - less,
                (r - less) * 2 / 3,
                CLOUD[tone],
            );
        }
    }
    // The bottom is flat.
    let (w, h) = c.image.dimensions();
    for x in 0..w {
        for y in h * 3 / 4..h {
            c.image[(x, y)] = image::Rgba([0; 4]);
        }
    }
}
