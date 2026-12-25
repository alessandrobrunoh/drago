//! Vharok. The feet and wing roots are in screen space; the head, hands and
//! wing sails have their own local pixel grids so their details move together.
use crate::{Point, paint::Canvas, palette::*};

const SHADE: Color = SCALE[0];
const RED_SCALE: Color = SCALE[1];
const SUN: Color = SCALE[2];
const IVORY: Color = BONE[2];

struct Brush<'a> {
    c: &'a mut Canvas,
    origin: Point,
    side: i32,
}

impl Brush<'_> {
    fn at(&self, (x, y): Point) -> Point {
        (self.origin.0 + self.side * x, self.origin.1 + y)
    }

    fn fill<const N: usize>(&mut self, color: Color, points: [Point; N]) {
        self.c.poly(&points.map(|p| self.at(p)), color);
    }

    fn line<const N: usize>(&mut self, color: Color, points: [Point; N]) {
        for pair in points.windows(2) {
            self.c.line(self.at(pair[0]), self.at(pair[1]), color);
        }
    }

    // Two overlapping rows of kite scales. The dark lower edge is the shadow
    // of the next row, not a complete border around each scale.
    fn scales(&mut self, x: i32, y: i32) {
        for (u, v) in [(x, y), (x + 5, y - 1), (x + 3, y + 3)] {
            self.line(SHADE, [(u - 1, v + 1), (u + 1, v + 2), (u + 3, v)]);
            self.line(SUN, [(u - 1, v), (u, v - 1), (u + 2, v - 1)]);
        }
    }
}

// Body drop, reach, head drop, wing span, wing lift, tail wave, jaw gap.
// Positive drops compress the pose against the planted feet.
struct Pose {
    drop: i32,
    reach: i32,
    nod: i32,
    span: i32,
    lift: i32,
    wave: i32,
    gape: i32,
}

fn pose(f: usize) -> Pose {
    let (drop, reach, nod, span, lift, wave, gape) = match f {
        0..=5 => [
            (0, 0, 0, 0, 0, 0, 0),
            (-1, 0, -1, 1, 1, 4, 0),
            (-2, -1, -3, 3, 3, 7, 0),
            (-2, -1, -3, 4, 4, 3, 0),
            (-1, 0, -2, 2, 2, -3, 0),
            (0, 1, 0, 0, -1, -5, 0),
        ][f],
        6..=13 => {
            let i = f - 6;
            let (y, x, h, s, l) = [
                (2, 3, 3, 2, -2),
                (3, 2, 5, 4, -5),
                (0, 0, 1, 1, -1),
                (-2, -1, -2, -2, 3),
            ][i % 4];
            (y, x, h, s, l, [0, 4, 8, 6, 0, -4, -7, -5][i], 0)
        }
        14..=20 => [
            (2, -2, 2, -3, -5, 2, 0),
            (-1, -5, -3, -6, 0, 6, 0),
            (-4, -7, -6, -3, 6, 9, 2),
            (-5, -8, -7, 0, 8, 10, 3),
            (5, 9, 9, 12, -9, -8, 6),
            (6, 7, 11, 8, -12, -6, 4),
            (2, 3, 4, 3, -4, -3, 1),
        ][f - 14],
        21..=25 => [
            (1, -1, 2, -2, -4, -3, 0),
            (0, -3, -2, -4, -2, 1, 0),
            (-2, -5, -6, -3, 1, 4, 0),
            (-4, -7, -10, 0, 5, 8, 0),
            (-6, -9, -14, 5, 8, 10, 0),
        ][f - 21],
        26..=29 => [
            (4, 10, 6, 13, -7, -5, 10),
            (3, 10, 6, 10, -4, -1, 9),
            (2, 10, 6, 8, -1, 3, 10),
            (3, 10, 6, 9, -2, 1, 9),
        ][f - 26],
        30..=37 => [
            (2, -1, 3, -4, -4, 4, 0),
            (4, -4, 6, -8, -8, 9, 0),
            (6, -6, 10, -13, -13, 15, 0),
            (3, -5, 5, -12, -8, 6, 1),
            (0, -5, 2, -14, -13, 0, 4),
            (-2, -3, -2, -9, -7, -8, 3),
            (3, 3, 5, 6, -6, -10, 2),
            (2, 2, 2, 3, -4, -5, 0),
        ][f - 30],
        38..=44 => [
            (2, 2, 4, -3, -4, 2, 0),
            (5, 3, 9, -9, -9, 6, 0),
            (7, 1, 12, -12, -15, 10, 0),
            (-6, -6, -18, 20, 10, -4, 12),
            (-8, -8, -22, 23, 14, -7, 14),
            (-7, -7, -20, 22, 12, -5, 13),
            (-4, -4, -14, 17, 8, -2, 10),
        ][f - 38],
        45..=51 => [
            (-3, -4, -8, 5, 7, 8, 4),
            (-5, -6, -11, 11, 10, 10, 6),
            (1, -1, 0, 14, 2, 6, 3),
            (7, 3, 10, 12, -6, 1, 1),
            (13, 8, 23, 9, -19, -2, 0),
            (15, 12, 30, 7, -31, -4, 0),
            (13, 11, 27, 6, -26, -3, 0),
        ][f - 45],
        _ => (15, 12, 30, 7, -32, -4, 0),
    };
    Pose {
        drop,
        reach,
        nod,
        span,
        lift,
        wave,
        gape,
    }
}

const fn forward(d: usize, distance: i32) -> Point {
    let diagonal = distance * 7 / 10;
    [
        (0, distance / 2),
        (diagonal, diagonal / 2),
        (distance, 0),
        (diagonal, -diagonal / 2),
        (0, -distance / 2),
    ][d]
}

fn add((x, y): Point, (u, v): Point) -> Point {
    (x + u, y + v)
}

const EYES: [Point; 5] = [(0, -33), (23, -33), (35, -38), (25, -45), (0, -46)];
// The lip stays fixed through the three-frame loop; the lower jaw pulses.
const LIP: [Point; 5] = [(0, 13), (15, 13), (18, 8), (18, 3), (0, -17)];
pub const MOUTH: [(i16, i16); 5] = {
    let mut result = [(0, 0); 5];
    let mut i = 0;
    while i < 5 {
        result[i] = (
            (EYES[i].0 + forward(i, 10).0 + LIP[i].0) as i16,
            -(EYES[i].1 + 6 + LIP[i].1) as i16,
        );
        i += 1;
    }
    result
};

pub fn frame(c: &mut Canvas, direction: usize, f: usize) {
    let p = pose(f);
    let turn = match f {
        31 | 32 => -1,
        33 => 1,
        34 => 4,
        35 => 6,
        36 => 7,
        _ => 0,
    };
    let angle = (direction as i32 + turn).rem_euclid(8) as usize;
    let d = angle.min(8 - angle);
    let mut head = add(EYES[d], (forward(d, p.reach).0, p.nod));
    if f >= 48 {
        // The chin comes to rest on the ground; facing away, that is higher up.
        head.1 += [1, 0, 2, 3, -1][d] * (p.drop - 7) / 4;
    }
    let rear = d >= 3;
    if !rear {
        tail(c, d, f, &p);
    }
    wing(c, d, &p, 1);
    leg(c, d, f, &p, false, 1);
    if d != 0 {
        leg(c, d, f, &p, true, 1);
    }
    if d == 4 {
        crown(c, d, head, f, &p);
    }
    body(c, d, f, &p, head);
    if !rear {
        leg(c, d, f, &p, false, -1);
    }
    wing(c, d, &p, -1);
    if d != 4 {
        crown(c, d, head, f, &p);
    }
    if d == 0 {
        leg(c, d, f, &p, true, 1);
    }
    leg(c, d, f, &p, true, -1);
    if rear {
        leg(c, d, f, &p, false, -1);
        tail(c, d, f, &p);
    }
    despeckle(c);
    c.outline(INK);
    if angle > 4 {
        image::imageops::flip_horizontal_in_place(&mut c.image);
    }
}

// Overlapping limbs can leave crumbs of a covered layer: single pixels, or up
// to three pixels of contour. Give them the most common color around them.
fn despeckle(c: &mut Canvas) {
    let ink = image::Rgba([INK[0], INK[1], INK[2], 255]);
    let around = |(x, y): (u32, u32)| {
        (y.saturating_sub(1)..=y + 1)
            .flat_map(move |v| (x.saturating_sub(1)..=x + 1).map(move |u| (u, v)))
            .filter(move |&at| at != (x, y))
    };
    // Repainting one crumb can strand its neighbor, so sweep a second time.
    for _ in 0..2 {
        let before = c.image.clone();
        for (x, y, &pixel) in before.enumerate_pixels() {
            if pixel[3] == 0 {
                continue;
            }
            let limit = if pixel == ink { 3 } else { 1 };
            let mut crumb = vec![(x, y)];
            let mut border = Vec::new();
            let mut next = 0;
            while next < crumb.len() && crumb.len() <= limit {
                for at in around(crumb[next]) {
                    match before.get_pixel_checked(at.0, at.1) {
                        Some(&other) if other == pixel => {
                            if !crumb.contains(&at) {
                                crumb.push(at);
                            }
                        }
                        Some(&other) if other[3] != 0 => border.push(other),
                        _ => {}
                    }
                }
                next += 1;
            }
            if crumb.len() > limit {
                continue;
            }
            let count = |color| border.iter().filter(|&&other| other == color).count();
            if let Some(&color) = border.iter().max_by_key(|&&color| count(color)) {
                c.image.put_pixel(x, y, color);
            }
        }
    }
}

// Each wing has a hooked thumb, a bowed leading edge and three fingers.
// The web between the fingers is pulled up in scallops, with a second
// shallower set of scallops where the underside falls into shadow.
#[rustfmt::skip]
fn wing(c:&mut Canvas,d:usize,p:&Pose,side:i32) {
    let far=side==1 && d!=0 && d!=4;
    let (x,y,width,height,sweep)=if far {
        [(0,0,0,0,0),(10,-29,40,36,-8),(8,-31,-42,38,10),
            (9,-29,41,33,-7),(0,0,0,0,0)][d]
    } else {
        [(10*side,-26,54*side,33,0),(-6,-24,-61,34,0),
            (6,-25,-65,31,0),(-1,-26,-62,32,1),(10*side,-25,54*side,33,0)][d]
    };
    let span=width+p.span*width.signum();
    let rise=(height+p.lift).max(13);
    let root=y+p.drop;
    let map=|(u,v):Point| {
        let px=x+u*span/56-sweep*v/34;
        let py=root+v*rise/34+u*p.drop.max(0)/110+(p.drop-8).max(0)*u/40;
        (px,py)
    };
    let mut paint=|color, points:&[Point]| {
        let vertices:Vec<_>=points.iter().copied().map(map).collect();
        c.poly(&vertices,color);
    };
    let [deep,web,light]=MEMBRANE;
    let rim=if far {RED_SCALE} else {SUN};
    let hide=if far {SHADE} else {RED_SCALE};
    paint(INK,&[(0,1),(7,-11),(17,-19),(23,-32),(28,-34),(42,-27),(51,-17),
        (56,-4),(58,6),(52,0),(48,-2),(42,-2),(40,0),(39,7),(33,1),
        (27,1),(24,3),(22,9),(16,4),(12,4),(7,7)]);
    paint(deep,&[(2,0),(24,-31),(39,-26),(50,-15),(57,4),(51,-2),
        (46,-4),(41,-3),(39,4),(34,0),(27,-1),(23,1),(22,6),(16,3),(10,3),(6,6)]);
    paint(web,&[(4,0),(24,-28),(20,-8),(21,4),(16,-1),(12,-2),(8,0),(5,4)]);
    paint(web,&[(26,-29),(34,-17),(38,2),(34,-4),(30,-6),(25,-6),(22,-1)]);
    paint(web,&[(29,-30),(41,-24),(50,-14),(55,-1),(49,-8),(43,-9),(39,-7)]);
    if !far {
        paint(light,&[(29,-25),(32,-19),(36,-7),(32,-11),(28,-12)]);
        paint(light,&[(35,-24),(45,-16),(49,-11),(43,-14),(41,-13)]);
        paint(light,&[(18,-13),(17,-6),(14,-7)]);
    }
    // Knuckles and the ribs that meet at the wrist.
    paint(deep,&[(23,-28),(27,-30),(24,-15),(21,-6),(22,7),(19,-4),(20,-16)]);
    paint(hide,&[(24,-29),(26,-28),(22,-12),(22,4),(20,-7)]);
    paint(deep,&[(26,-30),(29,-30),(39,-15),(39,6),(34,-12)]);
    paint(hide,&[(26,-30),(28,-30),(37,-15),(39,3),(35,-13)]);
    paint(rim,&[(28,-28),(35,-17),(37,-11),(34,-16)]);
    paint(SHADE,&[(0,0),(7,-11),(16,-18),(23,-31),(26,-33),(31,-32),
        (43,-25),(51,-16),(55,-5),(57,4),(49,-12),(40,-20),(29,-25),
        (26,-25),(21,-15),(16,-8),(10,-4),(5,4)]);
    paint(hide,&[(0,-1),(6,-10),(16,-18),(23,-31),(28,-33),(33,-31),
        (43,-25),(51,-16),(55,-5),(48,-15),(40,-22),(28,-27),
        (24,-26),(18,-15),(9,-8),(5,1)]);
    paint(rim,&[(1,-2),(6,-11),(15,-17),(11,-12),(8,-10)]);
    paint(rim,&[(16,-18),(23,-31),(27,-33),(33,-31),(41,-26),
        (32,-29),(26,-30),(23,-28),(20,-21)]);
    paint(rim,&[(44,-23),(50,-17),(52,-12)]);
    paint(INK,&[(22,-30),(21,-35),(24,-40),(24,-36),(28,-32),(25,-30)]);
    paint(BONE[1],&[(23,-31),(22,-35),(24,-39),(23,-35),(27,-32)]);
    paint(IVORY,&[(22,-34),(24,-39),(23,-34),(25,-32)]);
    paint(rim,&[(24,-29),(28,-30),(31,-28),(27,-28),(25,-26)]);
}

// A tapered ribbon with a hooked spearhead. Looking up the dragon's back
// brings the tail in front of the haunches, looking down puts it behind.
#[rustfmt::skip]
fn tail(c:&mut Canvas,d:usize,f:usize,p:&Pose) {
    let wave=p.wave;
    let fall=(p.drop-6).max(0);
    let (base,bend,curl,end)= [
        ((-4,-23),(-31,-39),(-50,8),(-66,-12-wave)),
        ((-13,-21),(-41,-22),(-56,8),(-70,-9-wave)),
        ((-17,-21),(-48,-24),(-58,9),(-78,-10-wave)),
        ((-14,-12),(-33,15),(-51,16),(-69,2-wave)),
        ((0,-11),(-1,21),(-29,27),(-52,14-wave))
    ][d];
    let sweep=f==34;
    let mut path=[(0,0);17];
    for (i,pos) in path.iter_mut().enumerate() {
        let t=i as i32;
        let a=16-t;
        let bezier=|v,w,x,y| (v*a*a*a+3*w*a*a*t+3*x*a*t*t+y*t*t*t)/4096;
        *pos=if sweep {
            add(forward(d,-18-4*t),((t-16)*[0,1,0,1,0][d],-15+t/2))
        } else {
            (bezier(base.0,bend.0,curl.0,end.0),
             bezier(base.1+p.drop,bend.1+fall,curl.1+fall,end.1+fall))
        };
    }
    let section=|i:usize,h:i32| {
        let (x,y)=path[i];
        let w=10-i as i32/2;
        let dx=if d==4 { (10-i as i32).max(if sweep {10} else {0}) } else {0};
        (x+h*w*dx/100,y+h*w*(10-dx)/100)
    };
    for (top,bottom,color) in [(-10,10,INK),(-10,8,SHADE),(4,7,BELLY[1]),(-9,2,RED_SCALE),(-8,-6,SUN)] {
        let vertices:Vec<_>=(0..17).map(|i|section(i,top)).chain((0..17).rev().map(|i|section(i,bottom))).collect();
        c.poly(&vertices,color);
    }
    for i in [3,6,9,12,15] {
        let (x,y)=section(i,-7);
        let h=9-i as i32/3;
        let mut b=Brush{c,origin:(x,y),side:-1};
        b.fill(INK,[(-3,1),(1,-5),(h,-h),(4,1),(1,3)]);
        b.fill(BONE[1],[(-2,1),(1,-4),(h-1,1-h),(3,1),(1,2)]);
        b.fill(IVORY,[(-2,0),(1,-4),(h-1,1-h),(1,-1)]);
    }
    let mut b=Brush{c,origin:path[16],side:-1};
    let tip=if sweep {forward(d,-14)} else {(14,if f>=49 {0} else {-8})};
    let point=if sweep {(-tip.0,tip.1)} else {tip};
    b.fill(INK,[(-5,2),(-1,-3),(-4,-9),(5,-7),point,(9,0),(1,5),(1,2)]);
    b.fill(SHADE,[(-4,1),(0,-3),(-3,-8),(5,-6),point,(8,0),(2,4),(2,1)]);
    b.fill(RED_SCALE,[(-4,1),(1,-3),(-2,-7),(5,-5),point,(6,-1),(1,1)]);
    b.fill(SUN,[(-3,0),(1,-3),(-2,-7),(5,-5),point,(5,-3)]);
}

#[rustfmt::skip]
fn leg(c:&mut Canvas,d:usize,f:usize,p:&Pose,front:bool,side:i32) {
    let near=side<0;
    let (hip,foot) = match (front,near) {
        (true,true)=> [((-14,-15),(-20,11)),((3,-14),(4,14)),((14,-17),(20,6)),((16,-19),(23,-3)),((-14,-23),(-23,-10))],
        (true,false)=> [((14,-15),(20,11)),((20,-19),(29,1)),((17,-23),(27,-6)),((6,-26),(7,-14)),((14,-23),(23,-10))],
        (false,true)=> [((-18,-24),(-28,-7)),((-17,-20),(-26,1)),((-17,-17),(-21,6)),((-6,-14),(-6,13)),((-14,-14),(-20,11))],
        (false,false)=> [((18,-24),(28,-7)),((-4,-25),(-5,-14)),((-15,-23),(-13,-6)),((-17,-19),(-25,0)),((14,-14),(20,11))],
    }[d];
    let mut paw=foot;
    if (6..14).contains(&f) {
        let phase=(f-6+if near {0} else {4}+if front {0} else {3})%8;
        paw=add(paw,forward(d,[7,4,0,-3,-6,-5,0,6][phase]));
        paw.1-=[0,0,0,0,0,4,7,5][phase];
    }
    let swipe=front && near && (14..=20).contains(&f);
    if swipe {
        let (reach,out,lift)=[(0,2,2),(-2,7,10),(0,15,20),(5,20,27),
            (42,-4,4),(32,-9,0),(12,-4,0)][f-14];
        paw=add(foot,forward(d,reach));
        paw.0-=out;
        paw.1-=lift;
        if d==0 && f<18 {
            // Seen from the front the claws rise next to the head, clear of the tail.
            paw.1-=lift*2/3;
        }
    }
    if f>=48 {
        let slide=p.drop-6;
        paw=add(foot,forward(d,if front {slide} else {-slide}));
        paw.0+=slide*side;
    }
    let (x,y)=add(hip,(forward(d,p.reach).0/3,p.drop.min(11)));
    let back=!front;
    let far=!near && (1..=3).contains(&d);
    let mut b=Brush{c,origin:(x,y),side:if d==0 || d==4 {side} else {-1}};
    let u=(paw.0-x)*b.side;
    let v=paw.1-y;
    let k=if back {6} else {4};
    let elbow=(u/2+k,v/2);
    let (a,h)=elbow;
    let hide=if far {SHADE} else {RED_SCALE};
    let light=if far {RED_SCALE} else {SUN};
    if swipe && (18..=19).contains(&f) {
        // Stretch the whole bicep into the blow, not just the fingertips.
        b.fill(INK,[(1,-6),(u/2,v/2-9),(u+3,v-8),(u-1,v),(u/2,v/2+4),(-4,6)]);
        b.fill(SHADE,[(1,-5),(u/2,v/2-8),(u+2,v-8),(u-1,v-1),(u/2,v/2+3),(-4,5)]);
        b.fill(RED_SCALE,[(1,-5),(u/2,v/2-8),(u+2,v-8),(u-1,v-3),(u/2,v/2),(-4,4)]);
        b.fill(SUN,[(1,-5),(u/2,v/2-8),(u+2,v-8),(u/2,v/2-6)]);
    }
    if swipe && (15..=17).contains(&f) && (d==0 || d==4) {
        // An arm raised sideways keeps its thickness across its own direction.
        let (x,y)=(u as f32,(v-4) as f32);
        let k=x.hypot(y).max(1.);
        let edge=|end:f32,across:f32| {
            ((end*x-across*y/k).round() as i32,(end*y+across*x/k).round() as i32)
        };
        for (top,bottom,color) in [(-7.,7.,INK),(-6.,6.,SHADE),(-6.,3.,hide),(-6.,-3.,light)] {
            b.fill(color,[edge(0.,top),edge(1.,top*0.7),edge(1.,bottom*0.7),edge(0.,bottom)]);
        }
    } else {
        // Forearm, with a bony spur on the outside of the elbow.
        b.fill(INK,[(-5,0),(3,-5),(a+5,h-3),(a+8,h-7),(a+6,h+1),
            (u+5,v-3),(u-5,v-3),(a-6,h+1)]);
        b.fill(SHADE,[(-4,0),(3,-4),(a+5,h-1),(a+7,h-5),(a+5,h+1),
            (u+4,v-3),(u-4,v-3),(a-5,h)]);
        b.fill(hide,[(-3,1),(3,-1),(a+3,h),(u+3,v-6),(u-3,v-4),(a-4,h)]);
        b.fill(light,[(a+2,h),(a+4,h),(u+3,v-7),(u+1,v-6)]);
    }
    let r=if back {10} else {8};
    b.fill(SHADE,[(-r,-1),(-r+4,-7),(1,-9),(r-3,-7),(r,-1),
        (r-1,4),(3,9),(0,7),(-4,8),(-r,4)]);
    b.fill(hide,[(-r,-1),(-r+4,-7),(1,-9),(r-3,-7),(r,-1),
        (r-2,3),(4,5),(2,3),(-2,6),(-r+2,3)]);
    b.fill(light,[(-4,-7),(1,-9),(r-3,-7),(r-1,-3),(4,-4),(2,-3),(2,-6)]);
    if !far {
        b.scales(-3,-3);
    }
    b.origin=paw;
    b.side=if d==0 || d==4 {side} else {1};
    b.fill(INK,[(-8,-2),(-7,-6),(-3,-9),(3,-9),(7,-6),(8,-1),(6,0),(-6,0)]);
    b.fill(SHADE,[(-7,-2),(-6,-6),(-3,-9),(3,-8),(7,-6),(7,-2),(4,-1),(-5,-1)]);
    b.fill(hide,[(-6,-5),(-3,-9),(3,-8),(6,-6),(4,-3),(-4,-3)]);
    b.line(light,[(-5,-6),(-2,-8),(1,-8)]);
    let profile=(1..=3).contains(&d);
    for (i,t) in [-5,0,5].into_iter().enumerate() {
        let y=if t==0 {0} else {-1};
        let skew=if profile {4} else {t/3};
        b.fill(SHADE,[(t-2,y-2),(t-1,y-5),(t+2,y-6),(t+3,y-2)]);
        b.line(hide,[(t-2,y-3),(t,y-5),(t+1,y-5)]);
        if !far {b.line(light,[(t-2,y-4),(t,y-5)]);}
        let tip=if swipe && f==18 {
            let (dx,dy)=forward(d,13-i as i32*2);
            (t+dx+skew,dy+2)
        } else if swipe && f<18 {(t+skew+1,y+4)} else {(t+skew,y+1)};
        b.fill(INK,[(t-2,y),(t-2,y-3),(t+1,y-4),(t+3,y-2),(tip.0+1,tip.1+1),(tip.0-1,tip.1+1)]);
        b.fill(BONE[if far {0} else {1}],[(t-1,y),(t-1,y-3),(t+1,y-3),(t+2,y-2),tip]);
        b.fill(BONE[if far {1} else {2}],[(t-1,y-1),(t-1,y-3),(t,y-3),tip]);
    }
}

#[rustfmt::skip]
fn body(c:&mut Canvas,d:usize,f:usize,p:&Pose,head:Point) {
    let mut b=Brush{c,origin:(0,p.drop),side:1};
    let (neck,high)=(head.0,head.1-p.drop);
    let shoulder=[0,10,16,12,0][d];
    let back=d>2;
    let wide=d==2;
    let belly=if wide {-6} else {-2};
    b.fill(SHADE,[(-24,-16),(-22,-26),(-14,-32),(-3,-34),(13,-32),
         (22,-26),(25,-15),(18,-7),(9,belly),(-9,belly),(-19,-8)]);
    b.fill(RED_SCALE,[(-24,-19),(-21,-27),(-14,-32),(-3,-34),(13,-32),
        (22,-26),(25,-17),(16,-12),(6,-11),(0,-13),(-7,-11),(-17,-14)]);
    b.fill(SUN,[(-19,-28),(-13,-32),(-2,-34),(10,-32),(4,-29),
        (-2,-29),(-6,-26),(-13,-27)]);
    if wide {
        b.fill(BELLY[0],[(-18,-13),(9,-14),(21,-16),(18,-9),(9,-6),(-7,-6)]);
        for i in [-10,-4,2,8] {
            b.fill(BELLY[1],[(i,-14),(i+6,-14),(i+3,-8),(i,-9)]);
        }
    }
    // Snake the neck between the shoulders and the jaw.
    b.origin.0=shoulder;
    let x=neck-shoulder;
    b.fill(SHADE,[(-14,-16),(-12,-29),(x-10,high-1),(x+8,high-2),
        (x+9,high+7),(14,-16),(10,belly-4),(0,belly),(-9,belly-4)]);
    b.fill(RED_SCALE,[(-14,-18),(-12,-29),(x-10,high-1),(x+8,high-2),
        (x+7,high+5),(10,-15),(4,-10),(-5,-12)]);
    if back {
        b.origin.0=0;
        b.scales(-11,-23);
        b.scales(5,-18);
        for j in 0..5 {
            let u=neck*j/5;
            let v=-12+(high+12)*j/5;
            let mut blade=Brush{c:b.c,origin:(u,v),side:1};
            blade.fill(SHADE,[(-6,-1),(1,5),(6,0),(1,-5)]);
            blade.fill(SUN,[(-5,-1),(0,-5),(3,-3),(0,-3)]);
            blade.fill(INK,[(-3,-1),(-1,-6),(3,-3),(0,3)]);
            blade.fill(BONE[1],[(-2,-1),(-1,-5),(2,-3),(0,2)]);
            blade.line(IVORY,[(-2,-1),(-1,-5)]);
        }
        return;
    }
    // The charge leaves the chest with the breath, so the mouth is brightest.
    let glow=match f {21..=25=>f-20,26=>1,_=>0};
    // Overlapping plastron plates, growing broader towards the chest.
    let low=if wide {belly-2} else {belly+1};
    let count=((low-high)/5).max(3);
    for i in 0..count {
        let y=low-(low-high-4)*i/count;
        let u=(x*i/count)+[0,2,6][d];
        let r=if wide {8} else {12} + (glow/2) as i32 - (i-count/2).abs().min(3);
        let [shadow,gold,lit]=if i<glow as i32+1 && glow>0 { HOLY } else { BELLY };
        b.fill(shadow,[(u-r,y-9),(u+r,y-9),(u+r,y-4),(u+4,y),(u-3,y),(u-r,y-4)]);
        b.fill(gold,[(u-r,y-9),(u+r-1,y-9),(u+r-2,y-4),(u+2,y-1),(u-3,y-1),(u-r,y-5)]);
        b.fill(lit,[(u-r+1,y-8),(u+3,y-8),(u+1,y-4),(u-3,y-3),(u-r+1,y-5)]);
    }
}

// Bone grows out of a dark socket, hooks back, then turns up at the tip.
#[rustfmt::skip]
fn horn(b:&mut Brush<'_>, sweep:i32) {
    let h=-18;
    b.fill(INK,[(-5,0),(-3,-5),(3,-8),(7+sweep,-9),(12+sweep,h),
        (11+sweep,-9),(7+sweep,-3),(1,3),(-3,4)]);
    b.fill(BONE[0],[(-4,0),(-2,-5),(4,-8),(7+sweep,-8),(12+sweep,h),
        (10+sweep,-9),(6+sweep,-3),(1,2),(-3,3)]);
    b.fill(BONE[1],[(-4,0),(-2,-5),(4,-8),(7+sweep,-8),(12+sweep,h),
        (9+sweep,-9),(6+sweep,-5),(1,0)]);
    b.fill(IVORY,[(-4,-1),(-2,-5),(4,-8),(7+sweep,-8),(12+sweep,h),
        (8+sweep,-8),(5+sweep,-6),(1,-5)]);
    b.line(BONE[0],[(2,-5),(3,-3),(5,-2)]);
    b.line(BONE[1],[(0,-5),(2,-6)]);
}

#[rustfmt::skip]
fn cheek(b:&mut Brush<'_>) {
    b.fill(INK,[(7,-5),(15,-6),(22,-10),(21,-5),(17,0),(21,0),
        (18,5),(12,7),(14,10),(9,9),(5,5)]);
    b.fill(SHADE,[(8,-5),(15,-5),(21,-9),(19,-3),(16,1),(20,1),
        (16,5),(10,6),(13,9),(8,7),(6,3)]);
    b.fill(RED_SCALE,[(9,-3),(16,-4),(21,-9),(18,-3),(12,1),(18,1),
        (15,4),(9,5),(7,2)]);
    b.fill(SUN,[(10,-3),(16,-5),(21,-9),(18,-5),(15,-3)]);
    b.line(SUN,[(12,2),(15,2),(18,1)]);
}

// Draw a scowling eye from the inner corner towards the temple.
#[rustfmt::skip]
fn eye(b:&mut Brush<'_>,shut:bool) {
    b.fill(SHADE,[(-1,0),(8,-5),(11,-5),(8,2),(5,4),(1,3)]);
    if !shut {
        b.fill(INK,[(0,0),(9,-5),(8,0),(6,3),(2,3),(0,2)]);
        b.fill(BELLY[1],[(1,0),(7,-3),(7,0),(5,2),(2,2)]);
        b.fill(BELLY[2],[(1,0),(7,-3),(6,0),(3,1)]);
        b.line(INK,[(3,0),(3,2)]);
    }
    b.line(INK,[(0,0),(8,-4),(10,-4)]);
    b.fill(RED_SCALE,[(-1,-2),(5,-7),(12,-9),(10,-6),(6,-5),(0,-1)]);
    b.fill(SUN,[(-1,-2),(4,-7),(11,-9),(8,-7),(5,-6)]);
}

#[rustfmt::skip]
fn crown(c:&mut Canvas,d:usize,head:Point,f:usize,p:&Pose) {
    let mut b=Brush{c,origin:head,side:1};
    let shut=f>=49;
    let gap=p.gape;
    let flame=(26..=29).contains(&f);
    if d==0 || d==4 {
        for side in [-1,1] {
            b.side=side;
            let origin=b.at((10,-7));
            horn(&mut Brush{c:b.c,origin,side},0);
            cheek(&mut b);
        }
        b.side=1;
        b.fill(INK,[(-13,2),(-14,-7),(-8,-12),(-3,-13),(0,-18),
            (3,-13),(8,-12),(14,-7),(13,2),(8,9),(-8,9)]);
        b.fill(SHADE,[(-12,2),(-13,-7),(-8,-11),(-3,-12),(0,-17),
            (3,-12),(8,-11),(13,-7),(12,2),(8,8),(-8,8)]);
        b.fill(RED_SCALE,[(-12,2),(-12,-7),(-5,-11),(-2,-11),(0,-16),
            (2,-11),(9,-9),(12,-6),(10,2),(6,5),(-8,5)]);
        if d==4 {
            b.scales(-9,-7);
            b.scales(3,-5);
            b.fill(SUN,[(-4,-10),(0,-16),(3,-10),(0,-12)]);
            if gap>5 {
                // In rear view the raised snout clears the brow ridge.
                let top = -14-gap/2;
                let heat=if flame {FIRE} else {MEMBRANE};
                b.fill(INK,[(-8,-11),(-7,top+2),(-4,top),(4,top),(7,top+2),(8,-11)]);
                b.fill(heat[1],[(-7,-12),(-6,top+3),(-3,top+1),(3,top+1),(6,top+3),(7,-12)]);
                b.fill(heat[2],[(-5,-12),(0,top+2),(5,-12)]);
                b.fill(RED_SCALE,[(-8,-10),(-5,-13),(0,-15),(5,-13),(8,-10)]);
                b.line(SUN,[(-7,-11),(0,-15),(5,-13)]);
            }
            return;
        }
        for side in [-1,1] {
            b.side=side;
            let origin=b.at((3,0));
            eye(&mut Brush{c:b.c,origin,side},shut);
        }
        b.side=1;
        b.fill(SUN,[(-5,-9),(-1,-12),(0,-16),(1,-11),(3,-8),(0,-6)]);
        b.fill(SHADE,[(-4,-7),(0,-5),(4,-7),(0,0)]);
        b.fill(BELLY[1],[(-2,-7),(0,-11),(2,-7),(0,-3)]);
        b.line(BELLY[2],[(-1,-7),(0,-10),(0,-6)]);
        let y=13+gap;
        b.fill(INK,[(-10,6),(10,6),(9,y-4),(5,y),(-5,y),(-9,y-4)]);
        b.fill(SHADE,[(-8,y-6),(8,y-6),(7,y-3),(4,y-1),(-4,y-1),(-7,y-3)]);
        b.fill(BELLY[1],[(-6,y-4),(6,y-4),(4,y-2),(-4,y-2)]);
        b.fill(INK,[(-9,6),(9,6),(7,y-6),(5,y-4),(-5,y-4),(-7,y-6)]);
        if gap>=4 {
            b.fill(MEMBRANE[0],[(-7,8),(7,8),(5,y-6),(0,y-4),(-5,y-6)]);
            b.fill(MEMBRANE[1],[(-6,y-6),(-3,y-10),(3,y-10),(6,y-6),(3,y-5),(-3,y-5)]);
            b.fill(MEMBRANE[2],[(-4,y-6),(-1,y-9),(2,y-9),(4,y-7),(0,y-6)]);
            if flame {
                b.fill(HOLY[0],[(-5,y-9),(-2,y-13),(2,y-13),(5,y-9),(2,y-5),(-2,y-5)]);
                b.fill(HOLY[1],[(-4,y-9),(-1,y-12),(1,y-12),(4,y-9),(1,y-6),(-1,y-6)]);
                b.fill(HOLY[2],[(-2,y-9),(0,y-11),(2,y-9),(0,y-7)]);
            }
            for x in [-6,6] {
                b.fill(BONE[1],[(x-1,y-5),(x,y-9),(x+1,y-6)]);
            }
        }
        for x in [-7i32,-3,3,7] {
            let len=if x.abs()==7 {5} else {3};
            b.fill(IVORY,[(x-1,7),(x+1,7),(x,7+len)]);
        }
        b.fill(SHADE,[(-9,6),(-6,3),(0,1),(6,3),(9,6),(8,8),(4,8),(0,9),(-8,8)]);
        b.fill(RED_SCALE,[(-8,5),(-6,3),(-3,3),(0,0),(3,3),(6,3),(8,6),(5,7),(-6,7)]);
        b.fill(SUN,[(-8,5),(-6,3),(-3,3),(0,0),(2,3),(-4,4)]);
        b.line(INK,[(-7,4),(-6,5),(-5,5),(-4,6)]);
        b.line(INK,[(7,4),(6,5),(5,5),(4,6)]);
        return;
    }
    let down=d==1;
    let up=d==3;
    let tilt=[0,5,0,-5][d];
    let tip=if down {18} else {21};
    let nose=tilt+3-if (41..=44).contains(&f) {6} else {0};
    let origin=b.at((6,-10));
    let side=if down {1} else {-1};
    horn(&mut Brush{c:b.c,origin,side},if down {-6} else {1});
    b.side = -1;
    cheek(&mut b);
    b.side=1;
    // Skull and the high central crest.
    b.fill(INK,[(-13,-5),(-9,-11),(-3,-13),(0,-18),(4,-13),(9,-11),
        (14,-5),(12,6),(3,10),(-6,9),(-12,5)]);
    b.fill(SHADE,[(-12,-5),(-8,-10),(-3,-12),(0,-17),(4,-12),(9,-10),
        (13,-5),(11,6),(2,9),(-6,8),(-11,5)]);
    b.fill(RED_SCALE,[(-12,-6),(-6,-11),(-2,-12),(0,-17),(4,-12),(9,-10),
        (12,-5),(11,1),(3,6),(-6,5)]);
    b.fill(SUN,[(-6,-10),(-2,-12),(0,-17),(0,-13),(5,-11),(8,-8),(2,-10)]);
    let origin=b.at((-8,-7));
    horn(&mut Brush{c:b.c,origin,side:-1},if down {2} else {7});
    if down {
        b.fill(INK,[(10,0),(14,-3),(14,2),(11,4)]);
        b.fill(BELLY[2],[(11,1),(13,-1),(13,2),(12,2)]);
    }
    let chin=nose+6+gap;
    let jaw=tip-2-gap/4;
    b.fill(INK,[(-6,4),(4,2),(tip,nose),(jaw+1,chin-3),(jaw-2,chin),
        (jaw-8,chin),(0,10),(-4,9)]);
    b.fill(SHADE,[(-4,5),(2,5),(jaw,chin-4),(jaw,chin-3),
        (jaw-3,chin-1),(jaw-8,chin-1),(-3,8)]);
    b.fill(BELLY[1],[(1,7),(jaw-1,chin-4),(jaw-3,chin-2),(jaw-8,chin-2)]);
    b.fill(INK,[(-2,4),(tip-2,nose-2),(jaw,chin-5),(jaw-4,chin-4)]);
    if gap>=4 {
        b.fill(MEMBRANE[0],[(0,4),(tip-2,nose),(jaw,chin-6),(jaw-4,chin-5)]);
        b.fill(MEMBRANE[1],[(5,5),(tip-2,nose+2),(jaw,chin-6),(jaw-3,chin-5)]);
        if flame {
            // Fire wells up from the throat and leaves a dark rim for the fangs.
            b.fill(HOLY[0],[(3,5),(tip-6,nose+2),(tip-3,nose+6),(jaw-4,chin-6)]);
            b.fill(HOLY[1],[(5,5),(tip-6,nose+3),(tip-4,nose+6),(jaw-5,chin-7)]);
        } else {
            b.fill(MEMBRANE[2],[(8,nose+4),(tip-2,nose+2),(jaw+1,chin-6),(jaw-4,chin-6)]);
        }
        b.fill(IVORY,[(jaw-3,chin-4),(jaw,chin-8),(jaw,chin-4)]);
    }
    for (x,y,len) in [(tip-3,nose,5),(tip-7,nose,3),(tip-11,(nose+3)/2,3)] {
        b.fill(IVORY,[(x-2,y),(x+1,y),(x,y+len)]);
    }
    b.fill(SHADE,[(3,-4),(10,-4),(tip-3,nose-6),(tip,nose-4),
        (tip,nose),(tip-2,nose+1),(tip-9,nose+1),(4,4),(-1,3)]);
    b.fill(RED_SCALE,[(4,-5),(10,-4),(tip-4,nose-6),(tip,nose-4),
        (tip-1,nose-1),(tip-6,nose),(8,2),(3,1)]);
    b.fill(SUN,[(8,-5),(11,-4),(tip-4,nose-6),(tip,nose-4),
        (tip-4,nose-4),(tip-7,nose-2)]);
    b.fill(INK,[(tip-5,nose-3),(tip-3,nose-3),(tip-4,nose-1)]);
    for (x,len) in [(tip-3,5),(tip-7,3)] {
        b.fill(INK,[(x-2,nose+1),(x+2,nose+1),(x,nose+len+1)]);
        b.fill(IVORY,[(x-1,nose+1),(x+1,nose+1),(x,nose+len)]);
    }
    b.fill(SUN,[(5,-10),(10,-8),(12,-5),(8,-6)]);
    let origin=b.at((if down {4} else {7},if up {-3} else {0}));
    eye(&mut Brush{c:b.c,origin,side:-1},shut);
    b.fill(SHADE,[(-11,0),(-5,2),(0,5),(-4,7),(-9,6)]);
    b.fill(RED_SCALE,[(-12,-1),(-6,1),(-1,5),(-7,4)]);
    b.line(SUN,[(-11,-1),(-6,1),(-4,3)]);
    if up {
        b.fill(RED_SCALE,[(-12,-5),(-4,-4),(0,1),(-1,7),(-8,9),(-13,4)]);
        b.scales(-11,-1);
    }
}
