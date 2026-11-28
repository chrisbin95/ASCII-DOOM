use crate::map::{Map, Tile};
use crate::player::Player;
use crate::raycaster::{FrameBuffer, Rgb};
use crate::sprites::{Entity, EntityKind};

pub fn draw_legend(frame: &mut FrameBuffer) {
    let width = 56i32;
    let height = 6i32;
    if frame.width < (width as usize + 22) || frame.height < 16 {
        return;
    }
    let x0 = 1i32;
    let y0 = 1i32;
    let border = Rgb(112, 123, 142);
    let panel_bg = Rgb(12, 14, 20);
    let text_fg = Rgb(215, 207, 190);

    for y in 0..height {
        for x in 0..width {
            frame.set_cell(x0 + x, y0 + y, ' ', border, panel_bg);
        }
    }
    for x in 0..width {
        let top_ch = if x == 0 {
            '┌'
        } else if x == width - 1 {
            '┐'
        } else {
            '─'
        };
        let bot_ch = if x == 0 {
            '└'
        } else if x == width - 1 {
            '┘'
        } else {
            '─'
        };
        frame.set_cell(x0 + x, y0, top_ch, border, panel_bg);
        frame.set_cell(x0 + x, y0 + height - 1, bot_ch, border, panel_bg);
    }
    for y in 1..height - 1 {
        frame.set_cell(x0, y0 + y, '│', border, panel_bg);
        frame.set_cell(x0 + width - 1, y0 + y, '│', border, panel_bg);
    }

    text_bg(frame, x0 + 2, y0, "INTEL / CONTROLS", Rgb(230, 206, 126), panel_bg);
    text_bg(frame, x0 + 2, y0 + 1, "RED WALLS:", Rgb(235, 92, 78), panel_bg);
    text_bg(frame, x0 + 15, y0 + 1, "Solid Brick Barrier", text_fg, panel_bg);

    text_bg(frame, x0 + 2, y0 + 2, "BLUE DOORS:", Rgb(74, 150, 235), panel_bg);
    text_bg(frame, x0 + 15, y0 + 2, "Steel Door - [E] Open", text_fg, panel_bg);

    text_bg(frame, x0 + 2, y0 + 3, "GREEN / YEL:", Rgb(64, 196, 112), panel_bg);
    text_bg(frame, x0 + 15, y0 + 3, "Tech Wall / Yellow = [EXIT]", text_fg, panel_bg);

    text_bg(frame, x0 + 2, y0 + 4, "CONTROLS:", Rgb(232, 177, 89), panel_bg);
    text_bg(
        frame,
        x0 + 12,
        y0 + 4,
        "[WASD]Move [◄/►]Turn [SPACE]Fire [R]Reset",
        text_fg,
        panel_bg,
    );
}

pub fn draw_minimap(frame: &mut FrameBuffer, map: &Map, player: &Player, entities: &[Entity]) {
    if frame.width < 28 || frame.height < 16 {
        return;
    }
    let (radius_x, radius_y) = if frame.width < 55 {
        (4i32, 3i32)
    } else {
        (7i32, 5i32)
    };
    let inner_w = radius_x * 2 + 1;
    let inner_h = radius_y * 2 + 1;
    let width = inner_w + 2;
    let height = inner_h + 2;
    let x0 = frame.width as i32 - width - 1;
    let y0 = 1i32;
    let border = Rgb(112, 123, 142);
    let panel_bg = Rgb(12, 14, 20);

    for y in 0..height {
        for x in 0..width {
            frame.set_cell(x0 + x, y0 + y, ' ', border, panel_bg);
        }
    }

    for x in 0..width {
        let top_ch = if x == 0 {
            '┌'
        } else if x == width - 1 {
            '┐'
        } else {
            '─'
        };
        let bot_ch = if x == 0 {
            '└'
        } else if x == width - 1 {
            '┘'
        } else {
            '─'
        };
        frame.set_cell(x0 + x, y0, top_ch, border, panel_bg);
        frame.set_cell(x0 + x, y0 + height - 1, bot_ch, border, panel_bg);
    }
    for y in 1..height - 1 {
        frame.set_cell(x0, y0 + y, '│', border, panel_bg);
        frame.set_cell(x0 + width - 1, y0 + y, '│', border, panel_bg);
    }
    text(frame, x0 + 2, y0, "MAP", Rgb(230, 206, 126));

    let px_tile = player.x.floor() as i32;
    let py_tile = player.y.floor() as i32;

    for dy in -radius_y..=radius_y {
        for dx in -radius_x..=radius_x {
            let mx = px_tile + dx;
            let my = py_tile + dy;
            let (ch, color) = match map.tile_at(mx, my) {
                Tile::Brick => ('#', Rgb(196, 74, 60)),
                Tile::Tech => ('%', Rgb(64, 196, 112)),
                Tile::Door => ('+', Rgb(74, 150, 235)),
                Tile::OpenDoor => ('_', Rgb(120, 205, 255)),
                Tile::Exit => ('E', Rgb(255, 224, 72)),
                Tile::Empty => ('.', Rgb(44, 52, 66)),
            };
            let sx = x0 + 1 + radius_x + dx;
            let sy = y0 + 1 + radius_y + dy;
            frame.set_cell(sx, sy, ch, color, panel_bg);
        }
    }

    for entity in entities.iter().filter(|entity| entity.alive) {
        let ex = entity.x.floor() as i32 - px_tile;
        let ey = entity.y.floor() as i32 - py_tile;
        if ex.abs() <= radius_x && ey.abs() <= radius_y {
            let (ch, color) = match entity.kind {
                EntityKind::Trooper => ('T', Rgb(255, 82, 68)),
                EntityKind::Health => ('+', Rgb(94, 238, 115)),
                EntityKind::Ammo => ('*', Rgb(255, 211, 74)),
            };
            frame.set_cell(
                x0 + 1 + radius_x + ex,
                y0 + 1 + radius_y + ey,
                ch,
                color,
                panel_bg,
            );
        }
    }

    let arrow = if player.dir_x.abs() > player.dir_y.abs() {
        if player.dir_x > 0.0 {
            '►'
        } else {
            '◄'
        }
    } else if player.dir_y > 0.0 {
        '▼'
    } else {
        '▲'
    };
    frame.set_cell(
        x0 + 1 + radius_x,
        y0 + 1 + radius_y,
        arrow,
        Rgb(255, 255, 255),
        panel_bg,
    );
}

pub fn draw_status(
    frame: &mut FrameBuffer,
    health: i32,
    ammo: i32,
    kills: usize,
    level: usize,
    prompt: &str,
    damage_flash: f64,
) {
    if frame.height < 3 {
        return;
    }
    let top = frame.height as i32 - 3;
    let background = if damage_flash > 0.0 {
        Rgb(96, 24, 24)
    } else {
        Rgb(39, 34, 34)
    };
    let width = frame.width as i32;
    for y in top..frame.height as i32 {
        for x in 0..width {
            frame.set_background(x, y, background);
            frame.set(x, y, ' ', Rgb(215, 207, 190));
        }
    }
    if width < 58 {
        text(
            frame,
            1,
            top,
            &format!("SECTOR {:02}", level),
            Rgb(232, 177, 89),
        );
        text(
            frame,
            (width - 7).max(12),
            top,
            &format!("LVL {:02}", level),
            Rgb(164, 194, 230),
        );
        let health = health.clamp(0, 100);
        text(
            frame,
            1,
            top + 1,
            &format!("HP {:>3}%", health),
            Rgb(242, 90, 74),
        );
        text(
            frame,
            10,
            top + 1,
            &format!("AM {:02}", ammo.max(0)),
            Rgb(255, 229, 123),
        );
        text(
            frame,
            18,
            top + 1,
            &format!("KL {:02}", kills),
            Rgb(255, 223, 206),
        );
        if !prompt.is_empty() {
            text(frame, 1, top + 2, prompt, Rgb(219, 211, 184));
        }
        return;
    }
    text(
        frame,
        2,
        top,
        &format!("SECTOR {:02} // COMBAT", level),
        Rgb(232, 177, 89),
    );
    text(frame, 2, top + 1, "HP", Rgb(242, 90, 74));
    let health = health.clamp(0, 100);
    for i in 0..10 {
        let color = if i * 10 < health {
            Rgb(218, 62, 49)
        } else {
            Rgb(83, 52, 50)
        };
        frame.set(
            6 + i,
            top + 1,
            if i * 10 < health { '█' } else { '░' },
            color,
        );
    }
    text(
        frame,
        18,
        top + 1,
        &format!("{:>3}%", health),
        Rgb(245, 224, 198),
    );
    text(frame, 26, top + 1, "AMMO", Rgb(236, 197, 94));
    text(
        frame,
        32,
        top + 1,
        &format!("{:02}", ammo.max(0)),
        Rgb(255, 229, 123),
    );
    text(frame, 39, top + 1, "KILLS", Rgb(193, 125, 117));
    text(
        frame,
        46,
        top + 1,
        &format!("{:02}", kills),
        Rgb(255, 223, 206),
    );
    text(
        frame,
        52,
        top + 1,
        &format!("LVL {:02}", level),
        Rgb(164, 194, 230),
    );
    if !prompt.is_empty() {
        text(frame, 2, top + 2, prompt, Rgb(219, 211, 184));
    }
}

pub fn text(frame: &mut FrameBuffer, x: i32, y: i32, value: &str, color: Rgb) {
    for (offset, ch) in value.chars().enumerate() {
        if x + offset as i32 >= frame.width as i32 {
            break;
        }
        frame.set(x + offset as i32, y, ch, color);
    }
}

fn text_bg(frame: &mut FrameBuffer, x: i32, y: i32, value: &str, color: Rgb, bg: Rgb) {
    for (offset, ch) in value.chars().enumerate() {
        if x + offset as i32 >= frame.width as i32 {
            break;
        }
        frame.set_cell(x + offset as i32, y, ch, color, bg);
    }
}

#[cfg(test)]
mod tests {
    use super::{draw_minimap, draw_status};
    use crate::map::Map;
    use crate::player::Player;
    use crate::raycaster::FrameBuffer;

    #[test]
    fn hud_draws_status_and_minimap_without_changing_frame_dimensions() {
        let mut frame = FrameBuffer::new(80, 32);
        let map = Map::new();
        draw_minimap(&mut frame, &map, &Player::at(2.5, 2.5), &[]);
        draw_status(&mut frame, 75, 24, 2, 1, "WASD MOVE  SPACE FIRE", 0.0);
        assert_eq!(frame.cells.len(), 80 * 32);
        assert_eq!(frame.get(2, 29).ch, 'S');
        assert_eq!(frame.get(2, 30).ch, 'H');
    }
}
