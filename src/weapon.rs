use crate::map::Map;
use crate::player::Player;
use crate::raycaster::{FrameBuffer, Rgb};
use crate::sprites::{has_line_of_sight, Entity, EntityKind};

#[derive(Clone, Debug)]
pub struct Weapon {
    pub ammo: i32,
    pub recoil: f64,
    pub cooldown: f64,
}

impl Default for Weapon {
    fn default() -> Self {
        Self {
            ammo: 24,
            recoil: 0.0,
            cooldown: 0.0,
        }
    }
}

impl Weapon {
    pub fn update(&mut self, dt: f64) {
        self.recoil = (self.recoil - dt * 3.5).max(0.0);
        self.cooldown = (self.cooldown - dt).max(0.0);
    }

    pub fn fire(&mut self, player: &Player, entities: &mut [Entity], map: &Map) -> Option<usize> {
        if self.ammo <= 0 || self.cooldown > 0.0 {
            return None;
        }
        self.ammo -= 1;
        self.cooldown = 0.28;
        self.recoil = 1.0;
        let max_range = 8.0;
        let mut target: Option<(usize, f64)> = None;
        for (index, entity) in entities.iter().enumerate() {
            if !entity.alive || entity.kind != EntityKind::Trooper {
                continue;
            }
            let dx = entity.x - player.x;
            let dy = entity.y - player.y;
            let along = dx * player.dir_x + dy * player.dir_y;
            let across = (dx * player.dir_y - dy * player.dir_x).abs();
            if along > 0.0
                && along <= max_range
                && across < 0.34
                && has_line_of_sight(map, player.x, player.y, entity.x, entity.y)
                && target.map(|(_, best)| along < best).unwrap_or(true)
            {
                target = Some((index, along));
            }
        }
        target.map(|(index, _)| {
            entities[index].take_damage(40);
            index
        })
    }
}

pub fn draw_weapon(frame: &mut FrameBuffer, recoil: f64, bob_phase: f64, hit_marker: f64) {
    let center_x = frame.width as i32 / 2;
    let center_y = frame.height as i32 / 2;
    if hit_marker > 0.0 {
        frame.set(center_x, center_y, '×', Rgb(255, 86, 68));
        frame.set(center_x - 1, center_y, '·', Rgb(255, 210, 80));
        frame.set(center_x + 1, center_y, '·', Rgb(255, 210, 80));
    } else {
        frame.set(center_x, center_y, '+', Rgb(180, 185, 195));
    }

    let art = [
        "      ▄██▄      ",
        "     ▐████▌     ",
        "    ▄█▓▓▓▓█▄    ",
        "   ▐████████▌   ",
        "  ▄█▒▒▒▒▒▒▒▒█▄  ",
        "  █▒▒▒▓██▓▒▒▒█  ",
        "  █▒▒▒▓██▓▒▒▒█  ",
        "  ▀▄▄▄▀  ▀▄▄▄▀  ",
    ];
    let bob_x = (bob_phase.cos() * 1.3).round() as i32;
    let bob_y = (bob_phase.sin().abs() * 1.1).round() as i32;
    let lift = (recoil * 2.5).round() as i32;
    let weapon_cx = center_x + bob_x;
    let hud_rows = if frame.height >= 14 { 3 } else { 0 };
    let start_y = frame.height as i32 - hud_rows - art.len() as i32 + lift + bob_y;
    for (row, line) in art.iter().enumerate() {
        let start_x = weapon_cx - line.chars().count() as i32 / 2;
        for (col, ch) in line.chars().enumerate() {
            if ch != ' ' {
                let (fg, bg) = if recoil > 0.72 && row <= 1 {
                    (Rgb(255, 230, 125), Rgb(120, 82, 28))
                } else if ch == '▒' {
                    // Walnut wood pump/grip
                    (Rgb(176, 108, 56), Rgb(72, 42, 22))
                } else if ch == '▓' {
                    // Receiver / rib accent
                    (Rgb(128, 138, 152), Rgb(42, 46, 54))
                } else {
                    // Solid gunmetal barrel & frame
                    (Rgb(186, 196, 210), Rgb(54, 60, 70))
                };
                frame.set_cell(start_x + col as i32, start_y + row as i32, ch, fg, bg);
            }
        }
    }

    if recoil > 0.62 {
        for (dx, dy, ch, fg, bg) in [
            (-3, 0, '*', Rgb(255, 165, 45), Rgb(105, 42, 12)),
            (3, 0, '*', Rgb(255, 165, 45), Rgb(105, 42, 12)),
            (-2, -1, '✦', Rgb(255, 220, 82), Rgb(145, 68, 18)),
            (2, -1, '✦', Rgb(255, 220, 82), Rgb(145, 68, 18)),
            (-1, -1, '▓', Rgb(255, 240, 145), Rgb(185, 105, 26)),
            (1, -1, '▓', Rgb(255, 240, 145), Rgb(185, 105, 26)),
            (0, -1, '█', Rgb(255, 252, 220), Rgb(235, 165, 48)),
            (-1, -2, '*', Rgb(255, 205, 68), Rgb(125, 52, 16)),
            (1, -2, '*', Rgb(255, 205, 68), Rgb(125, 52, 16)),
            (0, -2, '✦', Rgb(255, 245, 175), Rgb(185, 96, 24)),
            (0, -3, '·', Rgb(255, 210, 88), Rgb(95, 40, 14)),
        ] {
            frame.set_cell(weapon_cx + dx, start_y - 1 + dy, ch, fg, bg);
        }
    } else if recoil > 0.28 {
        for (dx, dy, ch) in [(-1, -1, '~'), (0, -2, '░'), (1, -1, '~'), (0, -3, '·')] {
            frame.set(weapon_cx + dx, start_y - 1 + dy, ch, Rgb(175, 178, 188));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Weapon;
    use crate::map::Map;
    use crate::player::Player;
    use crate::sprites::Entity;

    #[test]
    fn hitscan_hits_enemy_centered_on_forward_ray() {
        let map = Map::new();
        let player = Player::at(2.5, 2.5);
        let mut entities = vec![Entity::trooper(4.5, 2.5)];
        let mut weapon = Weapon::default();
        assert_eq!(weapon.fire(&player, &mut entities, &map), Some(0));
        assert_eq!(entities[0].health, 60);
    }

    #[test]
    fn hitscan_does_not_hit_target_far_from_crosshair() {
        let map = Map::new();
        let player = Player::at(2.5, 2.5);
        let mut entities = vec![Entity::trooper(4.5, 4.0)];
        let mut weapon = Weapon::default();
        assert_eq!(weapon.fire(&player, &mut entities, &map), None);
        assert_eq!(entities[0].health, 100);
    }
}
