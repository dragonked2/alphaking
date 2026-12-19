//! North-up local chart. Bake the server's walkability data once, then move a
//! small circular UV window over it. Only occupants and bearings change per tick.
use super::{BRONZE, FOCUS, GUARDING, HAIRLINE, INK, IVORY, LIFE, SILK, centered, polygon};
use super::{
    Hero, HudEvent, HudLayout, Overlay, Point, View, city, expedition, tracked_destination, vault,
    world,
};
use macroquad::prelude::*;

const RADIUS: f32 = 246.;
const PIXEL: f32 = 3.;
const SEGMENTS: usize = 48;
const BOUNDS: Vec2 = vec2(world::WIDTH, world::DEPTH);

fn ink(at: Point) -> Color {
    let x = at.x;
    let z = at.z;
    if x < 28. || z < 28. || x > world::WIDTH - 28. || z > world::DEPTH - 28. {
        return Color::new(0.11, 0.13, 0.11, 1.);
    }
    let road = (z - world::BRIDGE_Z).abs() < 26.;
    if x > world::RIVER_LEFT && x < world::RIVER_RIGHT {
        return if (z - world::BRIDGE_Z).abs() <= 45. {
            Color::new(0.84, 0.69, 0.45, 1.)
        } else {
            Color::new(0.145, 0.364, 0.402, 1.)
        };
    }
    if !world::walkable(at) {
        return Color::new(0.197, 0.184, 0.137, 1.);
    }
    if road && (88. ..=1711.).contains(&x)
        || (x - city::ENTRY.x).abs() < 11. && (world::BRIDGE_Z..city::DOCK.z).contains(&z)
        || (z - city::DOCK.z).abs() < 11. && (city::DOCK.x..=city::ENTRY.x).contains(&x)
        || (x - expedition::ENTRY.x).abs() < 10.
            && (world::BRIDGE_Z..expedition::ENTRY.z).contains(&z)
    {
        return Color::new(0.81, 0.706, 0.5, 1.);
    }
    if city::contains(at) || vault::contains(at) || expedition::is_observatory(at) {
        return Color::new(0.57, 0.526, 0.411, 1.);
    }
    Color::new(0.39, 0.447, 0.324, 1.)
}

fn bake() -> Mesh {
    let size = (BOUNDS / PIXEL).as_uvec2();
    let mut image = Image::gen_image_color(size.x as u16, size.y as u16, BLACK);
    for y in 0..size.y {
        for x in 0..size.x {
            image.set_pixel(x, y, ink(Point::new(x as f32 * PIXEL, y as f32 * PIXEL)));
        }
    }
    // The contour wash comes from the same walkability cells, so it
    // cannot move a wall or replace a passable road with a fake obstacle.
    let cells = image.bytes.clone();
    let stride = size.x as usize;
    for row in 1..size.y as usize - 1 {
        for col in 1..stride - 1 {
            let i = row * stride + col;
            let here = cells[i * 4] as f32;
            let cut = cells[(i - stride) * 4] as f32 - here;
            let relief = (cells[(i - 1) * 4] as f32 - here + cut) * 0.34;
            let x = col as f32;
            let y = row as f32;
            let grain = (x * 0.078 + y * 0.121).sin() * 4. + (x * 0.146 - y * 0.119).sin() * 4.;
            let tone = grain + relief.clamp(-36., 24.);
            for channel in 0..3 {
                let byte = &mut image.bytes[i * 4 + channel];
                *byte = (*byte as f32 + tone).clamp(0., 255.) as u8;
            }
        }
    }
    let mut indices = Vec::with_capacity(SEGMENTS * 3);
    for i in 0..SEGMENTS {
        indices.extend([0, (i + 1) as u16, ((i + 1) % SEGMENTS + 1) as u16]);
    }
    Mesh {
        vertices: Vec::with_capacity(SEGMENTS + 1),
        indices,
        texture: Some(Texture2D::from_image(&image)),
    }
}

thread_local! { static CHART: std::cell::RefCell<Mesh> = std::cell::RefCell::new(bake()); }

fn offset(at: Point, origin: Point) -> Vec2 {
    vec2(at.x - origin.x, at.z - origin.z) / RADIUS
}

pub(super) fn draw(
    g: HudLayout,
    frame: Rect,
    h: &Hero,
    v: &View,
    interactive: bool,
    out: &mut HudEvent,
) {
    let u = g.u;
    let hot = interactive && u.hit(frame);
    let c = frame.center();
    let radius = frame.w * 0.5 - 5.;
    polygon(u, c, 48, radius + 4., 0., INK);
    polygon(u, c, 48, radius + 3., 0., if hot { SILK } else { BRONZE });
    polygon(u, c, 48, radius + 2., 0., INK);
    CHART.with(|chart| {
        let mut mesh = chart.borrow_mut();
        mesh.vertices.clear();
        let mut vertex = |unit: Vec2, tint: Color| {
            let at = (c + unit * radius) * u.k;
            let uv = (vec2(h.at.x, h.at.z) + unit * RADIUS) / BOUNDS;
            mesh.vertices
                .push(Vertex::new(at.x, at.y, 0., uv.x, uv.y, tint));
        };
        vertex(Vec2::ZERO, WHITE);
        for i in 0..SEGMENTS {
            let a = i as f32 / SEGMENTS as f32 * std::f32::consts::TAU;
            vertex(vec2(a.cos(), a.sin()), Color::new(0.83, 0.83, 0.81, 1.));
        }
        draw_mesh(&mesh);
    });
    for i in 0..32 {
        let a = i as f32 * std::f32::consts::TAU / 32.;
        let d = vec2(a.cos(), a.sin());
        let major = i % 8 == 0;
        u.line(
            c + d * (radius - if major { 3. } else { 1. }),
            c + d * (radius + if major { 3. } else { 1. }),
            1.,
            if major { SILK } else { HAIRLINE },
        );
    }
    centered(u, "N", c.x, c.y - radius - 6., 10., SILK);
    let within = |p| {
        let d = offset(p, h.at);
        (d.length_squared() < 0.86).then_some(c + d * radius)
    };
    for at in [
        city::STEWARD,
        expedition::KEEPER,
        vault::KEEPER,
        world::TRADER,
        lantern_vale::post::MEI,
        lantern_vale::post::REN,
        world::ELDER,
    ] {
        if let Some(p) = within(at) {
            polygon(u, p, 4, 3., 0., INK);
            polygon(u, p, 4, 1.9, 0., IVORY);
        }
    }
    if let Some(p) = within(lantern_vale::works::BENCH) {
        polygon(u, p, 4, 4., 0., INK);
        polygon(u, p, 4, 2.7, 0., SILK);
    }
    for n in lantern_vale::works::NODES {
        if v.works.ready(n.id)
            && let Some(p) = within(n.at)
        {
            polygon(u, p, 8, 2.3, 0., INK);
            polygon(
                u,
                p,
                8,
                1.5,
                0.,
                if n.resource == lantern_vale::works::Resource::RiverReed {
                    GUARDING
                } else {
                    BRONZE
                },
            );
        }
    }
    for player in v.heroes.iter().filter(|p| p.id != h.id) {
        if let Some(p) = within(player.at) {
            polygon(u, p, 8, 3., 0., INK);
            polygon(u, p, 8, 2., 0., GUARDING);
        }
    }
    let mut visible_captains = 0;
    for foe in v.foes.iter().filter(|f| f.hp > 0) {
        if let Some(p) = within(foe.at) {
            if foe.wild {
                polygon(u, p, 8, 6., 0., INK);
                super::hunt::crest(u, p, 0.40, GUARDING);
                continue;
            }
            // Keep ordinary respawns and far raiders red. Only missing
            // bridge captains carry a gold ring, following their live position.
            if foe.id < 3
                && let Some(role) = foe.raider_role()
                && h.patrol_marks.is_some_and(|m| m & role.patrol_bit() == 0)
            {
                visible_captains |= role.patrol_bit();
                polygon(u, p, 12, 5., 0., INK);
                polygon(u, p, 12, 4., 0., SILK);
            }
            polygon(u, p, 4, 3., 0., INK);
            polygon(u, p, 4, 2.4, 0., LIFE);
        }
    }
    let delivery = v
        .road_event
        .carrying(h.id)
        .then_some(lantern_vale::road_event::EAST_DEPOT);
    let hunting = super::hunt::target(v).is_some_and(|f| f.at.distance(h.at) < 250.);
    // Do not paint a second opaque diamond over a marked captain. The
    // outside bearing still points to its camp when it leaves the chart.
    let pinned = delivery.or_else(|| (!hunting).then(|| tracked_destination(h)).flatten());
    if let Some(goal) = pinned
        && !h
            .patrol_remaining()
            .any(|role| role.patrol_home() == goal && visible_captains & role.patrol_bit() != 0)
    {
        let d = offset(goal, h.at);
        let pinned = d.clamp_length_max(0.94);
        let at = c + pinned * radius;
        if d.length() > 0.94 {
            let n = pinned.normalize();
            let side = vec2(-n.y, n.x);
            draw_triangle(
                (at + n * 6.) * u.k,
                (at + side * 4.) * u.k,
                (at - side * 4.) * u.k,
                SILK,
            );
        }
        polygon(u, at, 4, 5., 0., INK);
        polygon(u, at, 4, 3.9, 0., SILK);
        polygon(u, at, 4, 1.8, 0., BRONZE);
    }
    let dir = vec2(h.facing.x, h.facing.z).normalize_or(Vec2::X);
    let across = vec2(-dir.y, dir.x);
    for (scale, color) in [(1.32, INK), (0.91, IVORY), (0.5, FOCUS)] {
        draw_triangle(
            (c + dir * (5.4 * scale)) * u.k,
            (c - dir * 3. * scale + across * 3.3 * scale) * u.k,
            (c - dir * 3. * scale - across * 3.3 * scale) * u.k,
            color,
        );
    }
    if hot && u.clicked(frame) {
        out.open = Some(Overlay::Map);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn map_marks_collision_and_preserves_north_and_range() {
        let center = Point::new(500., 500.);
        assert_eq!(offset(center, center), Vec2::ZERO);
        assert_eq!(offset(Point::new(500., 500. - RADIUS), center), -Vec2::Y);
        let (x, z, _, _) = world::BUILDINGS[0];
        assert_ne!(ink(Point::new(x, z)), ink(world::CHAPTER_START));
        assert_ne!(
            ink(Point::new(world::RIVER_LEFT + 20., world::BRIDGE_Z)),
            ink(Point::new(world::RIVER_LEFT + 20., 100.))
        );
    }
}
