use crate::map::{Map, Tile, MAP_HEIGHT, MAP_WIDTH};
use crate::player::Player;
use crate::raycaster::Rgb;
use rand::Rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntityKind {
    Trooper,
    Health,
    Ammo,
}

#[derive(Clone, Debug)]
pub struct Entity {
    pub kind: EntityKind,
    pub x: f64,
    pub y: f64,
    pub health: i32,
    pub alive: bool,
    pub attack_cooldown: f64,
    pub muzzle_flash: f64,
    pub strafe_dir: f64,
    pub hit_flash: f64,
    pub death_timer: f64,
}

impl Entity {
    pub fn trooper(x: f64, y: f64) -> Self {
        Self {
            kind: EntityKind::Trooper,
            x,
            y,
            health: 100,
            alive: true,
            attack_cooldown: 0.6,
            muzzle_flash: 0.0,
            strafe_dir: 1.0,
            hit_flash: 0.0,
            death_timer: 0.0,
        }
    }

    pub fn pickup(kind: EntityKind, x: f64, y: f64) -> Self {
        Self {
            kind,
            x,
            y,
            health: 1,
            alive: true,
            attack_cooldown: 0.0,
            muzzle_flash: 0.0,
            strafe_dir: 1.0,
            hit_flash: 0.0,
            death_timer: 0.0,
        }
    }

    pub fn take_damage(&mut self, amount: i32) -> bool {
        if !self.alive || amount <= 0 {
            return false;
        }
        self.health = (self.health - amount).max(0);
        self.hit_flash = 0.16;
        if self.health == 0 {
            self.alive = false;
            if self.kind == EntityKind::Trooper {
                self.death_timer = 0.55;
            }
            true
        } else {
            false
        }
    }
}

pub fn update_ai(
    entities: &mut [Entity],
    player: &Player,
    map: &Map,
    dt: f64,
    health: &mut i32,
) -> i32 {
    let mut rng = rand::rng();
    let mut total_damage = 0;

    for entity in entities.iter_mut().filter(|e| e.kind == EntityKind::Trooper) {
        entity.hit_flash = (entity.hit_flash - dt).max(0.0);
        if !entity.alive {
            entity.death_timer = (entity.death_timer - dt).max(0.0);
            continue;
        }
        entity.attack_cooldown = (entity.attack_cooldown - dt).max(0.0);
        entity.muzzle_flash = (entity.muzzle_flash - dt).max(0.0);

        let dx = player.x - entity.x;
        let dy = player.y - entity.y;
        let distance = dx.hypot(dy);
        if distance > 10.0 || !has_line_of_sight(map, entity.x, entity.y, player.x, player.y) {
            continue;
        }

        if distance >= 2.5 {
            let perp_x = -dy / distance;
            let perp_y = dx / distance;
            let strafe_speed = 0.55 * dt * entity.strafe_dir;
            let nx = entity.x + perp_x * strafe_speed;
            let ny = entity.y + perp_y * strafe_speed;
            let clear = [-0.22, 0.22].iter().all(|ox| {
                [-0.22, 0.22]
                    .iter()
                    .all(|oy| !map.is_solid((nx + ox).floor() as i32, (ny + oy).floor() as i32))
            });
            if clear {
                entity.x = nx;
                entity.y = ny;
            } else {
                entity.strafe_dir = -entity.strafe_dir;
            }
        }

        if entity.attack_cooldown == 0.0 {
            entity.muzzle_flash = 0.24;
            entity.attack_cooldown = 1.4;
            entity.strafe_dir = -entity.strafe_dir;
            let hit_chance = (1.0 - (distance - 2.5).max(0.0) * 0.06).clamp(0.45, 0.90);
            if rng.random::<f64>() < hit_chance {
                let damage = 10;
                *health = (*health - damage).max(0);
                total_damage += damage;
            }
        }
    }

    total_damage
}

pub fn has_line_of_sight(map: &Map, x0: f64, y0: f64, x1: f64, y1: f64) -> bool {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let steps = (dx.hypot(dy) * 12.0).ceil() as usize;
    if steps == 0 {
        return true;
    }
    (1..steps).all(|i| {
        let t = i as f64 / steps as f64;
        !map.is_solid((x0 + dx * t).floor() as i32, (y0 + dy * t).floor() as i32)
    })
}

pub fn render_exit_beacon(
    frame: &mut crate::raycaster::FrameBuffer,
    z_buffer: &[f64],
    player: &Player,
    map: &Map,
    time: f64,
) {
    let mut exit_pos = None;
    'outer: for y in 0..MAP_HEIGHT as i32 {
        for x in 0..MAP_WIDTH as i32 {
            if map.tile_at(x, y) == Tile::Exit {
                exit_pos = Some((x as f64 + 0.5, y as f64 + 0.5));
                break 'outer;
            }
        }
    }
    let Some((ex, ey)) = exit_pos else {
        return;
    };
    let inverse_det = 1.0 / (player.plane_x * player.dir_y - player.dir_x * player.plane_y);
    let rel_x = ex - player.x;
    let rel_y = ey - player.y;
    let transform_x = inverse_det * (player.dir_y * rel_x - player.dir_x * rel_y);
    let transform_y = inverse_det * (-player.plane_y * rel_x + player.plane_x * rel_y);
    if transform_y <= 0.15 || transform_y > 22.0 {
        return;
    }
    let screen_x = (frame.width as f64 * 0.5 * (1.0 + transform_x / transform_y)).round() as i32;
    let pulse = (time * 5.0).sin() > 0.0;
    let art: &[&str] = if transform_y >= 8.0 {
        &["[E]", "███"]
    } else if transform_y >= 4.5 {
        &["╔═══╗", "║EXT║", "║▓▓▓║", "╚═══╝"]
    } else if pulse {
        &[
            "  ▲ EXIT ▲  ",
            " ╔════════╗ ",
            " ║▓▓EXIT▓▓║ ",
            " ║████████║ ",
            " ║▓▓░░░░▓▓║ ",
            " ╚════════╝ ",
        ]
    } else {
        &[
            "  △ EXIT △  ",
            " ╔════════╗ ",
            " ║░░EXIT░░║ ",
            " ║▓▓▓▓▓▓▓▓║ ",
            " ║████████║ ",
            " ╚════════╝ ",
        ]
    };
    let sprite_width = art.iter().map(|l| l.chars().count()).max().unwrap_or(1);
    let sprite_height = art.len();
    let start_x = screen_x - (sprite_width as i32 / 2);
    let start_y = (frame.height as f64 * 0.48).round() as i32 - sprite_height as i32 / 2;
    let fade = (1.0 / (1.0 + transform_y * 0.08)).max(0.42);
    for (row, line) in art.iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            if ch == ' ' {
                continue;
            }
            let base = if matches!(ch, '╔' | '╗' | '╚' | '╝' | '═' | '║' | '▲' | '△') {
                Rgb(255, 218, 74)
            } else if ch.is_ascii_alphabetic() {
                Rgb(255, 255, 255)
            } else {
                Rgb(68, 240, 122)
            };
            let fg = Rgb(
                (base.0 as f64 * fade) as u8,
                (base.1 as f64 * fade) as u8,
                (base.2 as f64 * fade) as u8,
            );
            let x = start_x + col as i32;
            let y = start_y + row as i32;
            if x >= 0
                && (x as usize) < frame.width
                && z_buffer.get(x as usize).copied().unwrap_or(0.0) > transform_y
            {
                if matches!(ch, '█' | '▓' | '░') {
                    frame.set_cell(x, y, ch, fg, Rgb(18, 68, 36));
                } else {
                    frame.set(x, y, ch, fg);
                }
            }
        }
    }
}

pub fn render_entities(
    frame: &mut crate::raycaster::FrameBuffer,
    z_buffer: &[f64],
    player: &Player,
    entities: &[Entity],
    time: f64,
) {
    let mut visible: Vec<(f64, &Entity)> = entities
        .iter()
        .filter(|entity| entity.alive || entity.death_timer > 0.0)
        .map(|entity| ((entity.x - player.x).hypot(entity.y - player.y), entity))
        .collect();
    visible.sort_by(|a, b| b.0.total_cmp(&a.0));
    let inverse_det = 1.0 / (player.plane_x * player.dir_y - player.dir_x * player.plane_y);
    for (_distance, entity) in visible {
        let rel_x = entity.x - player.x;
        let rel_y = entity.y - player.y;
        let transform_x = inverse_det * (player.dir_y * rel_x - player.dir_x * rel_y);
        let transform_y = inverse_det * (-player.plane_y * rel_x + player.plane_x * rel_y);
        if transform_y <= 0.15 || transform_y > 18.0 {
            continue;
        }
        let screen_x =
            (frame.width as f64 * 0.5 * (1.0 + transform_x / transform_y)).round() as i32;
        let (art, bob_y): (&[&str], i32) = match entity.kind {
            EntityKind::Trooper if !entity.alive && entity.death_timer > 0.36 => (
                &[
                    " * ▄███▄ * ",
                    "  (█x_x█)  ",
                    " /▓▒███▒▓\\ ",
                    "  /▒▓ ▓▒\\  ",
                    "  ▄█▀ ▀█▄  ",
                ],
                0,
            ),
            EntityKind::Trooper if !entity.alive && entity.death_timer > 0.18 => (
                &[
                    "   . . .   ",
                    "  ▄███▄    ",
                    " /▓▒█▒▓\\   ",
                    " ▄█▀ ▀█▄   ",
                ],
                1,
            ),
            EntityKind::Trooper if !entity.alive => (
                &["  ~  ~  ~  ", " ▄▓▒███▒▓▄ "],
                2,
            ),
            EntityKind::Trooper if transform_y >= 8.0 => (
                &[" ▄█▄ ", " ▓█▓ ", " ▒ ▒ "],
                0,
            ),
            EntityKind::Trooper if transform_y >= 4.5 => (
                &["  ▄██▄  ", " (█oo█) ", " /▓██▓\\ ", "  ▒▓▓▒  ", "  ▓  ▓  "],
                0,
            ),
            EntityKind::Trooper if entity.muzzle_flash > 0.0 => (
                &[
                    "   ▄███▄   ",
                    "  (█>_<█) *",
                    " /▓▒███▒▓=*",
                    "  ▓█===█▓  ",
                    "  ▒▓| |▓▒  ",
                    "  ▄█▀ ▀█▄  ",
                ],
                0,
            ),
            EntityKind::Trooper => (
                &[
                    "   ▄███▄   ",
                    "  (█o_o█)  ",
                    " /▓▒███▒▓\\ ",
                    "  ▓█===█▓  ",
                    "  ▒▓| |▓▒  ",
                    "  ▄█▀ ▀█▄  ",
                ],
                0,
            ),
            EntityKind::Health => {
                let bob = ((time * 3.8 + entity.x).sin() * 0.7).round() as i32;
                let pulse = (time * 5.0 + entity.y).sin() > 0.2;
                let art: &[&str] = if transform_y >= 8.0 {
                    &["[+]", "---"]
                } else if transform_y >= 4.5 {
                    if pulse {
                        &["  ✦  ", "[ + ]", " --- "]
                    } else {
                        &["  ·  ", "[ + ]", " --- "]
                    }
                } else if pulse {
                    &["   ✦   ", " .===. ", "|[ + ]|", " `---' "]
                } else {
                    &["   ·   ", " .===. ", "|[ + ]|", " `---' "]
                };
                (art, bob)
            }
            EntityKind::Ammo => {
                let bob = ((time * 3.5 + entity.y).sin() * 0.7).round() as i32;
                let pulse = (time * 5.0 + entity.x).sin() > 0.2;
                let art: &[&str] = if transform_y >= 8.0 {
                    &["iii", "---"]
                } else if transform_y >= 4.5 {
                    if pulse {
                        &["  ✦  ", "|iii|", " --- "]
                    } else {
                        &["  ·  ", "|iii|", " --- "]
                    }
                } else if pulse {
                    &["   ✦   ", " .===. ", " |iii| ", " `---' "]
                } else {
                    &["   ·   ", " .===. ", " |iii| ", " `---' "]
                };
                (art, bob)
            }
        };
        let sprite_width = art
            .iter()
            .map(|line| line.chars().count())
            .max()
            .unwrap_or(1);
        let sprite_height = art.len();
        let start_x = screen_x - (sprite_width as i32 / 2);
        let start_y =
            (frame.height as f64 * 0.48).round() as i32 - sprite_height as i32 / 2 + bob_y;
        for (row, line) in art.iter().enumerate() {
            for (column, ch) in line.chars().enumerate() {
                if ch == ' ' {
                    continue;
                }
                let base = sprite_cell_color(entity, row, column, ch, time);
                let fade = (1.0 / (1.0 + transform_y * 0.14)).max(0.32);
                let color = Rgb(
                    (base.0 as f64 * fade) as u8,
                    (base.1 as f64 * fade) as u8,
                    (base.2 as f64 * fade) as u8,
                );
                let x = start_x + column as i32;
                let y = start_y + row as i32;
                if x >= 0
                    && (x as usize) < frame.width
                    && z_buffer.get(x as usize).copied().unwrap_or(0.0) > transform_y
                {
                    if entity.kind == EntityKind::Trooper
                        && matches!(ch, '█' | '▓' | '▒')
                    {
                        let bg = Rgb(
                            (color.0 as f64 * 0.48) as u8,
                            (color.1 as f64 * 0.48) as u8,
                            (color.2 as f64 * 0.48) as u8,
                        );
                        frame.set_cell(x, y, ch, color, bg);
                    } else {
                        frame.set(x, y, ch, color);
                    }
                }
            }
        }
    }
}

fn sprite_cell_color(entity: &Entity, row: usize, column: usize, ch: char, time: f64) -> Rgb {
    match entity.kind {
        EntityKind::Trooper => {
            if !entity.alive {
                return if entity.death_timer > 0.36 {
                    if ch == '*' {
                        Rgb(255, 200, 70)
                    } else {
                        Rgb(240, 110, 70)
                    }
                } else if entity.death_timer > 0.18 {
                    Rgb(185, 68, 56)
                } else {
                    Rgb(135, 125, 120)
                };
            }
            if entity.hit_flash > 0.0 {
                return Rgb(255, 244, 196);
            }
            if entity.muzzle_flash > 0.0 && (ch == '*' || (ch == '=' && column >= 9)) {
                return Rgb(255, 215, 64);
            }
            let camo = match (row * 3 + column) % 4 {
                0 => Rgb(84, 114, 62),  // olive green
                1 => Rgb(134, 120, 78), // khaki tan
                2 => Rgb(62, 86, 48),   // forest green
                _ => Rgb(78, 66, 46),   // earth brown
            };
            match row {
                0 => Rgb(92, 118, 68), // camo helmet
                1 => {
                    if ch == 'o' || ch == '>' || ch == '<' {
                        Rgb(255, 76, 64) // glowing red visor
                    } else if ch == '█' || ch == '(' || ch == ')' || ch == '_' {
                        Rgb(108, 128, 86)
                    } else {
                        Rgb(220, 178, 148)
                    }
                }
                2 | 3 => {
                    if ch == '=' {
                        Rgb(188, 198, 212) // rifle barrel
                    } else {
                        camo // army camouflage shirt
                    }
                }
                _ => {
                    if ch == '▀' || ch == '▄' {
                        Rgb(58, 52, 46) // combat boots
                    } else {
                        camo // army camouflage pants
                    }
                }
            }
        }
        EntityKind::Health => {
            if row == 0 {
                Rgb(130, 255, 175) // floating sparkle
            } else if ch == '+' {
                let beat = ((time * 6.0).sin() + 1.0) * 0.5;
                if beat > 0.5 {
                    Rgb(255, 72, 72)
                } else {
                    Rgb(255, 145, 145)
                }
            } else if ch == '[' || ch == ']' {
                Rgb(130, 235, 155)
            } else {
                Rgb(232, 238, 244) // white medkit shell
            }
        }
        EntityKind::Ammo => {
            if row == 0 {
                Rgb(255, 238, 120) // floating sparkle
            } else if ch == 'i' {
                let glint = ((time * 6.0 + column as f64).sin() + 1.0) * 0.5;
                if glint > 0.5 {
                    Rgb(255, 208, 58)
                } else {
                    Rgb(235, 156, 42)
                }
            } else {
                Rgb(138, 158, 112) // olive ammo crate
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Entity, EntityKind};

    #[test]
    fn entity_damage_clamps_health_and_reports_death_once() {
        let mut trooper = Entity::trooper(3.0, 1.5);
        assert!(!trooper.take_damage(40));
        assert_eq!(trooper.health, 60);
        assert!(trooper.take_damage(90));
        assert_eq!(trooper.health, 0);
        assert!(!trooper.take_damage(50));
        assert!(!trooper.alive);
        assert!(trooper.death_timer > 0.0);
    }

    #[test]
    fn pickups_start_alive_and_are_not_combat_targets() {
        let pickup = Entity::pickup(EntityKind::Ammo, 2.0, 2.0);
        assert!(pickup.alive);
        assert_eq!(pickup.health, 1);
    }
}
