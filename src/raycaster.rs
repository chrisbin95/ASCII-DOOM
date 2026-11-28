use crate::map::{Map, Tile};
use crate::player::Player;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

#[derive(Clone, Copy, Debug)]
pub struct Cell {
    pub ch: char,
    pub fg: Rgb,
    pub bg: Rgb,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            ch: ' ',
            fg: Rgb(180, 180, 180),
            bg: Rgb(10, 12, 18),
        }
    }
}

#[derive(Clone, Debug)]
pub struct FrameBuffer {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<Cell>,
}

impl FrameBuffer {
    pub fn new(width: usize, height: usize) -> Self {
        let width = width.max(1);
        let height = height.max(1);
        Self {
            width,
            height,
            cells: vec![Cell::default(); width * height],
        }
    }

    pub fn set(&mut self, x: i32, y: i32, ch: char, fg: Rgb) {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            let cell = &mut self.cells[y as usize * self.width + x as usize];
            cell.ch = ch;
            cell.fg = fg;
        }
    }

    pub fn set_cell(&mut self, x: i32, y: i32, ch: char, fg: Rgb, bg: Rgb) {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            let cell = &mut self.cells[y as usize * self.width + x as usize];
            cell.ch = ch;
            cell.fg = fg;
            cell.bg = bg;
        }
    }

    pub fn set_background(&mut self, x: i32, y: i32, bg: Rgb) {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            self.cells[y as usize * self.width + x as usize].bg = bg;
        }
    }

    pub fn get(&self, x: usize, y: usize) -> Cell {
        self.cells[y * self.width + x]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RayHit {
    pub distance: f64,
    pub tile: Tile,
    pub side: usize,
    pub wall_x: f64,
    pub map_x: i32,
    pub map_y: i32,
}

pub fn cast_ray(map: &Map, start_x: f64, start_y: f64, ray_x: f64, ray_y: f64) -> RayHit {
    let mut map_x = start_x.floor() as i32;
    let mut map_y = start_y.floor() as i32;
    let delta_x = if ray_x.abs() < 1e-12 {
        f64::INFINITY
    } else {
        (1.0 / ray_x).abs()
    };
    let delta_y = if ray_y.abs() < 1e-12 {
        f64::INFINITY
    } else {
        (1.0 / ray_y).abs()
    };
    let step_x;
    let step_y;
    let mut side_x;
    let mut side_y;
    if ray_x < 0.0 {
        step_x = -1;
        side_x = (start_x - map_x as f64) * delta_x;
    } else {
        step_x = 1;
        side_x = (map_x as f64 + 1.0 - start_x) * delta_x;
    }
    if ray_y < 0.0 {
        step_y = -1;
        side_y = (start_y - map_y as f64) * delta_y;
    } else {
        step_y = 1;
        side_y = (map_y as f64 + 1.0 - start_y) * delta_y;
    }
    let mut side;
    for _ in 0..(map.tiles().len() + 4) {
        if side_x < side_y {
            side_x += delta_x;
            map_x += step_x;
            side = 0;
        } else {
            side_y += delta_y;
            map_y += step_y;
            side = 1;
        }
        let tile = map.tile_at(map_x, map_y);
        if tile.is_solid() {
            let distance = if side == 0 {
                (map_x as f64 - start_x + (1 - step_x) as f64 / 2.0) / ray_x
            } else {
                (map_y as f64 - start_y + (1 - step_y) as f64 / 2.0) / ray_y
            }
            .max(0.001);
            let wall_coord = if side == 0 {
                start_y + distance * ray_y
            } else {
                start_x + distance * ray_x
            };
            return RayHit {
                distance,
                tile,
                side,
                wall_x: wall_coord - wall_coord.floor(),
                map_x,
                map_y,
            };
        }
    }
    RayHit {
        distance: 32.0,
        tile: Tile::Brick,
        side: 0,
        wall_x: 0.5,
        map_x,
        map_y,
    }
}

pub fn render_world(
    map: &Map,
    player: &Player,
    width: usize,
    height: usize,
    time: f64,
) -> (FrameBuffer, Vec<f64>) {
    let mut frame = FrameBuffer::new(width, height);
    let mut z_buffer = vec![f64::INFINITY; frame.width];
    let horizon = (frame.height as f64 * 0.5).max(1.0);

    for y in 0..frame.height {
        if (y as f64) < horizon {
            let t = 1.0 - (y as f64 / horizon).clamp(0.0, 1.0);
            let bg = lerp_rgb(Rgb(10, 12, 18), Rgb(22, 26, 38), t);
            let fg = lerp_rgb(Rgb(16, 20, 30), Rgb(36, 44, 62), t);
            for x in 0..frame.width {
                let ch = if (x + y * 3) % 11 == 0 { '·' } else { ' ' };
                frame.set_cell(x as i32, y as i32, ch, fg, bg);
            }
        } else {
            let denom = (frame.height as f64 - horizon).max(1.0);
            let t = ((y as f64 - horizon) / denom).clamp(0.0, 1.0);
            let bg = lerp_rgb(Rgb(18, 16, 14), Rgb(48, 42, 36), t);
            let fg = lerp_rgb(Rgb(28, 25, 22), Rgb(72, 63, 54), t);
            for x in 0..frame.width {
                let ch = if (x + y * 2) % 9 == 0 { '.' } else { ' ' };
                frame.set_cell(x as i32, y as i32, ch, fg, bg);
            }
        }
    }

    for x in 0..frame.width {
        let camera_x = 2.0 * x as f64 / frame.width as f64 - 1.0;
        let ray_x = player.dir_x + player.plane_x * camera_x;
        let ray_y = player.dir_y + player.plane_y * camera_x;
        let hit = cast_ray(map, player.x, player.y, ray_x, ray_y);
        let distance = hit.distance.max(0.001);
        z_buffer[x] = distance;
        let effective_height = (frame.height as f64).min(frame.width as f64 * 0.75);
        let slice_height = (effective_height / distance).min(frame.height as f64 * 2.0) as usize;
        let top = ((frame.height as i32 - slice_height as i32) / 2).max(0) as usize;
        let bottom = (top + slice_height).min(frame.height);
        let door_open = if hit.tile == Tile::Door {
            map.door_open_progress(hit.map_x, hit.map_y)
        } else {
            0.0
        };
        let draw_bottom = if door_open > 0.0 {
            let remaining = ((bottom - top) as f64 * (1.0 - door_open)).round() as usize;
            top + remaining
        } else {
            bottom
        };
        let wall_fg = wall_color(hit.tile, hit.side, distance, time);
        let wall_bg = scale_rgb(wall_fg, 0.55);
        let slice_len = (bottom - top).max(1) as f64;
        let corner_shade = if hit.wall_x < 0.05 || hit.wall_x > 0.95 {
            0.80
        } else {
            1.0
        };
        for y in top..draw_bottom {
            let rel_y = (y - top) as f64 / slice_len;
            let vert_shade = if y == top {
                1.14
            } else if y + 1 >= draw_bottom {
                0.76
            } else {
                1.0
            };
            let shade = corner_shade * vert_shade;
            if hit.tile == Tile::Door {
                let (ch, fg, bg) = door_cell(hit.wall_x, rel_y, door_open, hit.side, distance);
                frame.set_cell(x as i32, y as i32, ch, scale_rgb(fg, shade), scale_rgb(bg, shade));
            } else if hit.tile == Tile::Exit {
                let (ch, fg, bg) = exit_door_cell(hit.wall_x, rel_y, hit.side, distance, time);
                frame.set_cell(x as i32, y as i32, ch, scale_rgb(fg, shade), scale_rgb(bg, shade));
            } else {
                let ch = animated_wall_glyph(hit.tile, distance, hit.wall_x, y, time);
                frame.set_cell(
                    x as i32,
                    y as i32,
                    ch,
                    scale_rgb(wall_fg, shade),
                    scale_rgb(wall_bg, shade),
                );
            }
        }

        // Wall-base ambient occlusion shadow + subtle colored floor reflection
        if draw_bottom < frame.height && distance < 12.0 {
            let ao_cell = frame.get(x, draw_bottom);
            frame.set_cell(
                x as i32,
                draw_bottom as i32,
                ao_cell.ch,
                scale_rgb(ao_cell.fg, 0.62),
                scale_rgb(ao_cell.bg, 0.58),
            );
            let refl_rows = ((draw_bottom - top) / 4).clamp(1, 4);
            let refl_color = if hit.tile == Tile::Door {
                Rgb(58, 128, 210)
            } else {
                wall_fg
            };
            for r in 1..=refl_rows {
                let ry = draw_bottom + r;
                if ry >= frame.height {
                    break;
                }
                let cell = frame.get(x, ry);
                let strength = (0.20 * (1.0 - r as f64 / (refl_rows as f64 + 1.0)))
                    * (1.0 / (1.0 + distance * 0.14));
                let fg = lerp_rgb(cell.fg, refl_color, strength * 1.4);
                let bg = lerp_rgb(cell.bg, refl_color, strength);
                let ch = if r == 1 && (x + ry) % 2 == 0 { '·' } else { cell.ch };
                frame.set_cell(x as i32, ry as i32, ch, fg, bg);
            }
        }
    }
    (frame, z_buffer)
}

fn door_cell(
    wall_x: f64,
    rel_y: f64,
    door_open: f64,
    side: usize,
    distance: f64,
) -> (char, Rgb, Rgb) {
    let side_factor = if side == 1 { 0.78 } else { 1.0 };
    let dist_factor = (1.0 / (1.0 + distance * 0.10)).max(0.30);
    let f = side_factor * dist_factor;
    let tint = |r: f64, g: f64, b: f64| Rgb((r * f) as u8, (g * f) as u8, (b * f) as u8);

    if wall_x < 0.11 || wall_x > 0.89 {
        return ('║', tint(115.0, 145.0, 185.0), tint(32.0, 48.0, 72.0));
    }
    if rel_y < 0.12 || rel_y > 0.88 {
        return ('═', tint(125.0, 165.0, 215.0), tint(38.0, 62.0, 96.0));
    }
    if (wall_x - 0.5).abs() < 0.08 && (rel_y - 0.5).abs() < 0.11 {
        let lock_fg = if door_open > 0.0 {
            tint(94.0, 245.0, 145.0)
        } else {
            tint(255.0, 210.0, 72.0)
        };
        return ('◈', lock_fg, tint(28.0, 44.0, 72.0));
    }
    if (wall_x - 0.5).abs() < 0.035 {
        return ('│', tint(35.0, 65.0, 110.0), tint(20.0, 36.0, 60.0));
    }
    let rib = (rel_y - 0.32).abs() < 0.04 || (rel_y - 0.68).abs() < 0.04;
    if rib {
        ('─', tint(140.0, 192.0, 245.0), tint(46.0, 88.0, 142.0))
    } else {
        ('▒', tint(82.0, 152.0, 232.0), tint(36.0, 74.0, 124.0))
    }
}

fn exit_door_cell(
    wall_x: f64,
    rel_y: f64,
    side: usize,
    distance: f64,
    time: f64,
) -> (char, Rgb, Rgb) {
    let side_factor = if side == 1 { 0.80 } else { 1.0 };
    let dist_factor = (1.0 / (1.0 + distance * 0.09)).max(0.35);
    let f = side_factor * dist_factor;
    let tint = |r: f64, g: f64, b: f64| Rgb((r * f) as u8, (g * f) as u8, (b * f) as u8);

    if wall_x < 0.12 || wall_x > 0.88 {
        return ('║', tint(228.0, 188.0, 78.0), tint(76.0, 58.0, 18.0));
    }
    if rel_y < 0.12 || rel_y > 0.88 {
        return ('═', tint(248.0, 212.0, 92.0), tint(92.0, 72.0, 22.0));
    }
    if (wall_x - 0.5).abs() < 0.08 && (rel_y - 0.5).abs() < 0.11 {
        return ('◈', tint(255.0, 250.0, 195.0), tint(138.0, 108.0, 28.0));
    }
    let wave = ((wall_x * 9.0 + rel_y * 6.0 - time * 5.0).sin() + 1.0) * 0.5;
    let ch = if wave > 0.72 {
        '▓'
    } else if wave > 0.35 {
        '▒'
    } else {
        '░'
    };
    (
        ch,
        tint(255.0, 210.0 + 35.0 * wave, 64.0 + 45.0 * wave),
        tint(108.0 + 24.0 * wave, 84.0 + 20.0 * wave, 18.0),
    )
}

fn animated_wall_glyph(tile: Tile, distance: f64, wall_x: f64, y: usize, time: f64) -> char {
    match tile {
        Tile::Tech => {
            let wave = ((wall_x * 6.0 + y as f64 * 0.4 - time * 4.5).sin() + 1.0) * 0.5;
            if distance > 7.5 {
                ':'
            } else if wave > 0.72 {
                '≈'
            } else if wave > 0.4 {
                '▓'
            } else {
                '█'
            }
        }
        Tile::Exit => {
            let pulse = ((y as f64 * 0.6 - time * 7.0).sin() + 1.0) * 0.5;
            if pulse > 0.65 {
                '▓'
            } else {
                '█'
            }
        }
        _ => wall_glyph(distance, wall_x),
    }
}

fn wall_glyph(distance: f64, wall_x: f64) -> char {
    let seam = (wall_x * 4.0).fract() < 0.08;
    if distance < 1.6 {
        if seam { '▓' } else { '█' }
    } else if distance < 3.2 {
        if seam { '▒' } else { '▓' }
    } else if distance < 5.5 {
        '▒'
    } else if distance < 9.0 {
        '#'
    } else {
        ':'
    }
}

fn wall_color(tile: Tile, side: usize, distance: f64, time: f64) -> Rgb {
    let (r, g, b) = match tile {
        Tile::Brick => (188.0, 58.0, 48.0),
        Tile::Tech => {
            let pulse = 0.85 + 0.15 * (time * 3.5).sin();
            (48.0 * pulse, 204.0 * pulse, 102.0 * pulse)
        }
        Tile::Door => (58.0, 138.0, 228.0),
        Tile::Exit => {
            let pulse = 0.82 + 0.18 * (time * 5.0).sin();
            (245.0 * pulse, 208.0 * pulse, 68.0 * pulse)
        }
        Tile::Empty | Tile::OpenDoor => (150.0, 150.0, 150.0),
    };
    let side_factor = if side == 1 { 0.72 } else { 1.0 };
    let distance_factor = (1.0 / (1.0 + distance * 0.11)).max(0.28);
    let factor = side_factor * distance_factor;
    Rgb((r * factor) as u8, (g * factor) as u8, (b * factor) as u8)
}

fn lerp_rgb(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    Rgb(
        (a.0 as f64 + (b.0 as f64 - a.0 as f64) * t) as u8,
        (a.1 as f64 + (b.1 as f64 - a.1 as f64) * t) as u8,
        (a.2 as f64 + (b.2 as f64 - a.2 as f64) * t) as u8,
    )
}

fn scale_rgb(color: Rgb, factor: f64) -> Rgb {
    Rgb(
        (color.0 as f64 * factor) as u8,
        (color.1 as f64 * factor) as u8,
        (color.2 as f64 * factor) as u8,
    )
}

#[cfg(test)]
mod tests {
    use super::{cast_ray, render_world, Rgb};
    use crate::map::Map;
    use crate::player::Player;

    #[test]
    fn dda_returns_perpendicular_distance_to_first_wall() {
        let map = Map::test_corridor();
        let hit = cast_ray(&map, 1.5, 1.5, 1.0, 0.0);
        assert!((hit.distance - 0.5).abs() < 1e-10);
        assert_eq!(hit.side, 0);
    }

    #[test]
    fn renderer_builds_one_depth_value_per_column_with_shaded_floor_and_ceiling() {
        let map = Map::new();
        let player = Player::at(2.5, 2.5);
        let (frame, depth) = render_world(&map, &player, 72, 32, 0.0);
        assert_eq!(frame.cells.len(), 72 * 32);
        assert_eq!(depth.len(), 72);
        assert!(depth.iter().all(|d| d.is_finite() && *d > 0.0));
        assert_ne!(frame.get(0, 0).bg, Rgb(0, 0, 0));
        assert_ne!(frame.get(0, 31).bg, Rgb(0, 0, 0));
    }
}
