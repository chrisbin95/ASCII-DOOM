use crate::map::Map;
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
    pub walk_phase: f64,
}

impl Entity {
    pub fn trooper(x: f64, y: f64) -> Self {
        Self::trooper_for_level(x, y, 1)
    }

    pub fn trooper_for_level(x: f64, y: f64, level: usize) -> Self {
        let hp = 90 + (level.max(1) as i32) * 10;
        Self {
            kind: EntityKind::Trooper,
            x,
            y,
            health: hp,
            alive: true,
            attack_cooldown: (1.05 - (level.saturating_sub(1) as f64) * 0.025).max(0.55),
            muzzle_flash: 0.0,
            strafe_dir: 1.0,
            hit_flash: 0.0,
            death_timer: 0.0,
            walk_phase: 0.0,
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
            walk_phase: 0.0,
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
                self.death_timer = 3.8;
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
    level: usize,
) -> i32 {
    let mut rng = rand::rng();
    let mut total_damage = 0;
    let shot_cooldown = (1.65 - (level.saturating_sub(1) as f64) * 0.04).max(0.85);
    let shot_damage = 7 + (level as i32 / 3);
    let acc_bonus = (level.saturating_sub(1) as f64) * 0.01;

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
        if distance > 8.5 || !has_line_of_sight(map, entity.x, entity.y, player.x, player.y) {
            continue;
        }

        if distance < 0.85 {
            // Instant-kill close-quarters stab
            let stab_damage = (*health).max(1);
            *health = 0;
            total_damage += stab_damage;
            entity.muzzle_flash = 0.24;
            continue;
        }

        if distance > 6.5 {
            // Advance into fair firing range before shooting
            let step = 0.85 * dt;
            let nx = entity.x + (dx / distance) * step;
            let ny = entity.y + (dy / distance) * step;
            if entity_can_stand(map, nx, ny) {
                entity.x = nx;
                entity.y = ny;
                entity.walk_phase += dt * 7.5;
            }
            continue;
        }

        if distance >= 2.2 {
            let perp_x = -dy / distance;
            let perp_y = dx / distance;
            let strafe_speed = 0.55 * dt * entity.strafe_dir;
            let nx = entity.x + perp_x * strafe_speed;
            let ny = entity.y + perp_y * strafe_speed;
            if entity_can_stand(map, nx, ny) {
                entity.x = nx;
                entity.y = ny;
                entity.walk_phase += dt * 6.0;
            } else {
                entity.strafe_dir = -entity.strafe_dir;
            }
        }

        if entity.attack_cooldown == 0.0 {
            entity.muzzle_flash = 0.24;
            entity.attack_cooldown = shot_cooldown;
            entity.strafe_dir = -entity.strafe_dir;
            let hit_chance = (0.76 - distance * 0.07 + acc_bonus).clamp(0.30, 0.85);
            if rng.random::<f64>() < hit_chance {
                *health = (*health - shot_damage).max(0);
                total_damage += shot_damage;
            }
        }
    }

    total_damage
}

fn entity_can_stand(map: &Map, x: f64, y: f64) -> bool {
    [-0.22, 0.22].iter().all(|ox| {
        [-0.22, 0.22]
            .iter()
            .all(|oy| !map.is_solid((x + ox).floor() as i32, (y + oy).floor() as i32))
    })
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

pub fn render_entities(
    frame: &mut crate::raycaster::FrameBuffer,
    z_buffer: &[f64],
    player: &Player,
    entities: &[Entity],
    time: f64,
    player_dead: bool,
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
        if !entity.alive && entity.kind == EntityKind::Trooper && entity.death_timer <= 0.8 {
            if ((entity.death_timer * 14.0) as i32) % 2 == 1 {
                continue;
            }
        }
        let screen_x =
            (frame.width as f64 * 0.5 * (1.0 + transform_x / transform_y)).round() as i32;
        let close_buf: [&'static str; 12];
        let (art, bob_y): (&[&str], i32) = match entity.kind {
            EntityKind::Trooper if !entity.alive && entity.death_timer > 3.55 => {
                if transform_y < 2.6 {
                    (
                        &[
                            "  *  ▄█████▄  *  ",
                            "    █████████    ",
                            "     x_____x     ",
                            "  /▓▓▒█████▒▓▓\\  ",
                            "  ▓▓▓██████═══╾  ",
                            "  ▒▒▓███████▓▒▒  ",
                            "    /▓██ ██▓\\    ",
                            "    ▄██▀ ▀██▄    ",
                        ],
                        0,
                    )
                } else {
                    (
                        &[
                            " * ▄███▄ * ",
                            "   x___x   ",
                            " /▓▒███▒▓\\ ",
                            "  /▒▓ ▓▒\\  ",
                            "  ▄█▀ ▀█▄  ",
                        ],
                        0,
                    )
                }
            }
            EntityKind::Trooper if !entity.alive && entity.death_timer > 3.3 => {
                if transform_y < 2.6 {
                    (
                        &[
                            "    .  .  .  .   ",
                            "    ▄████████▄   ",
                            "   /▓▓▒████▒▓▓\\  ",
                            "   ▄██▀    ▀██▄  ",
                        ],
                        1,
                    )
                } else {
                    (
                        &[
                            "   . . .   ",
                            "  ▄███▄    ",
                            " /▓▒█▒▓\\   ",
                            " ▄█▀ ▀█▄   ",
                        ],
                        1,
                    )
                }
            }
            EntityKind::Trooper if !entity.alive => {
                if transform_y < 2.6 {
                    (&[" ▄▓▒█████████▒▓▄ ", " ▀█████████████▀ "], 0)
                } else {
                    (&[" ▄▓▒███▒▓▄ "], 0)
                }
            }
            EntityKind::Trooper if transform_y >= 8.0 => (
                &[" ▄█▄ ", " ▓█▓ ", " ▒ ▒ "],
                0,
            ),
            EntityKind::Trooper if transform_y >= 5.0 => (
                if player_dead {
                    &["  ▄██▄  ", "  ^‿‿^  ", " /▓██▓═╾", "  ▒▓▓▒  ", "  ▓  ▓  "]
                } else if entity.muzzle_flash > 0.0 {
                    &["  ▄██▄  ", "  >__<  ", " /▓██▓═*", "  ▒▓▓▒  ", "  ▓  ▓  "]
                } else if (entity.walk_phase * 1.2).sin() > 0.0 {
                    &["  ▄██▄  ", "  ò__ó  ", " /▓██▓═╾", "  ▒▓▓▒  ", " ▓   ▓  "]
                } else {
                    &["  ▄██▄  ", "  ò__ó  ", " /▓██▓═╾", "  ▒▓▓▒  ", "  ▓  ▓  "]
                },
                0,
            ),
            EntityKind::Trooper if transform_y < 1.6 => {
                let stride = (entity.walk_phase * 1.2).sin() > 0.0;
                let face = if player_dead {
                    "      ^_‿‿‿_^      "
                } else if entity.muzzle_flash > 0.0 {
                    "      >_____<      "
                } else {
                    "      ò_____ó      "
                };
                let (arm_r, gun_r, mid_r) = if entity.muzzle_flash > 0.0 {
                    (
                        "  /▓▓▓▒█████▒▓▓▓\\✦ ",
                        "  ▓▓▓▓███████═══*✦ ",
                        "  ▒▒▓▓███████▓▓▒▒* ",
                    )
                } else {
                    (
                        "  /▓▓▓▒█████▒▓▓▓\\  ",
                        "  ▓▓▓▓███████═══╾  ",
                        "  ▒▒▓▓███████▓▓▒▒  ",
                    )
                };
                close_buf = if stride {
                    [
                        "     ▄███████▄     ",
                        "    ███████████    ",
                        "    ███████████    ",
                        face,
                        arm_r,
                        gun_r,
                        mid_r,
                        "   ▒▒▓███████▓▒▒   ",
                        "     ▒▓██ ██▓▒     ",
                        "    ▓▓██   ██▓▓    ",
                        "    ▓▓██   ██▓▓    ",
                        "   ▄██▀     ▀██▄   ",
                    ]
                } else {
                    [
                        "     ▄███████▄     ",
                        "    ███████████    ",
                        "    ███████████    ",
                        face,
                        arm_r,
                        gun_r,
                        mid_r,
                        "   ▒▒▓███████▓▒▒   ",
                        "     ▒▓██ ██▓▒     ",
                        "     ▓▓██ ██▓▓     ",
                        "     ▓▓██ ██▓▓     ",
                        "     ▄██▀ ▀██▄     ",
                    ]
                };
                (&close_buf, 0)
            }
            EntityKind::Trooper if transform_y < 2.6 => {
                let stride = (entity.walk_phase * 1.2).sin() > 0.0;
                if player_dead {
                    (
                        &[
                            "     ▄█████▄     ",
                            "    █████████    ",
                            "     ^_‿‿‿_^     ",
                            "  /▓▓▒█████▒▓▓\\  ",
                            "  ▓▓▓██████═══╾  ",
                            "  ▒▒▓███████▓▒▒  ",
                            "    ▒▓██ ██▓▒    ",
                            "    ▓▓█   █▓▓    ",
                            "    ▄██▀ ▀██▄    ",
                        ],
                        0,
                    )
                } else if entity.muzzle_flash > 0.0 {
                    (
                        &[
                            "     ▄█████▄     ",
                            "    █████████    ",
                            "     >_____<     ",
                            "  /▓▓▒█████▒▓▓\\✦ ",
                            "  ▓▓▓██████═══*✦ ",
                            "  ▒▒▓███████▓▒▒* ",
                            "    ▒▓██ ██▓▒    ",
                            "    ▓▓█   █▓▓    ",
                            "   ▄██▀   ▀██▄   ",
                        ],
                        0,
                    )
                } else if stride {
                    (
                        &[
                            "     ▄█████▄     ",
                            "    █████████    ",
                            "     ò_____ó     ",
                            "  /▓▓▒█████▒▓▓\\  ",
                            "  ▓▓▓██████═══╾  ",
                            "  ▒▒▓███████▓▒▒  ",
                            "    ▒▓██ ██▓▒    ",
                            "   ▓▓█     █▓▓   ",
                            "  ▄██▀      ▀██▄ ",
                        ],
                        0,
                    )
                } else {
                    (
                        &[
                            "     ▄█████▄     ",
                            "    █████████    ",
                            "     ò_____ó     ",
                            "  /▓▓▒█████▒▓▓\\  ",
                            "  ▓▓▓██████═══╾  ",
                            "  ▒▒▓███████▓▒▒  ",
                            "    ▒▓██ ██▓▒    ",
                            "    ▓▓█   █▓▓    ",
                            "    ▄██▀ ▀██▄    ",
                        ],
                        0,
                    )
                }
            }
            EntityKind::Trooper if player_dead => (
                &[
                    "   ▄███▄   ",
                    "   ^_‿_^   ",
                    " /▓▒███▒▓\\ ",
                    "  ▓████══╾ ",
                    "  ▒▓| |▓▒  ",
                    "  ▄█▀ ▀█▄  ",
                ],
                0,
            ),
            EntityKind::Trooper if entity.muzzle_flash > 0.0 => (
                &[
                    "   ▄███▄   ",
                    "   >___<   ",
                    " /▓▒███▒▓* ",
                    "  ▓████══*✦",
                    "  ▒▓| |▓▒* ",
                    "  ▄█▀ ▀█▄  ",
                ],
                0,
            ),
            EntityKind::Trooper => {
                let stride = (entity.walk_phase * 1.2).sin() > 0.0;
                if stride {
                    (
                        &[
                            "   ▄███▄   ",
                            "   ò___ó   ",
                            " /▓▒███▒▓\\ ",
                            "  ▓████══╾ ",
                            "  ▒▓|  |▓▒ ",
                            " ▄█▀    ▀█▄",
                        ],
                        0,
                    )
                } else {
                    (
                        &[
                            "   ▄███▄   ",
                            "   ò___ó   ",
                            " /▓▒███▒▓\\ ",
                            "  ▓████══╾ ",
                            "  ▒▓| |▓▒  ",
                            "  ▄█▀ ▀█▄  ",
                        ],
                        0,
                    )
                }
            }
            EntityKind::Health => {
                let bob = ((time * 3.8 + entity.x).sin() * 0.5).round() as i32;
                let art: &[&str] = if transform_y >= 8.0 {
                    &["[+]"]
                } else if transform_y >= 4.5 {
                    &["██████", "█[+]██", "ʜᴇᴀʟᴛʜ"]
                } else {
                    &["████████", "██[+]███", "█ʜᴇᴀʟᴛʜ█"]
                };
                (art, bob)
            }
            EntityKind::Ammo => {
                let bob = ((time * 3.5 + entity.y).sin() * 0.5).round() as i32;
                let art: &[&str] = if transform_y >= 8.0 {
                    &["[i]"]
                } else if transform_y >= 4.5 {
                    &["██████", "█[ii]█", "█ᴀᴍᴍᴏ█"]
                } else {
                    &["████████", "██[ii]██", "██ᴀᴍᴍᴏ██"]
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
        let floor_y = floor_y_for_depth(frame, transform_y);
        let start_y = floor_y - sprite_height as i32 + bob_y;

        // Subtle soft contact shadow on the floor beneath entities and pickups
        if entity.alive || entity.death_timer > 0.18 {
            let shadow_half = (sprite_width as i32 / 3).max(1);
            let sy = floor_y;
            if sy >= 0 && (sy as usize) < frame.height {
                for sx in (screen_x - shadow_half)..=(screen_x + shadow_half) {
                    if sx >= 0
                        && (sx as usize) < frame.width
                        && z_buffer.get(sx as usize).copied().unwrap_or(0.0) > transform_y
                    {
                        let cell = frame.get(sx as usize, sy as usize);
                        let dark_bg = Rgb(
                            (cell.bg.0 as f64 * 0.62) as u8,
                            (cell.bg.1 as f64 * 0.62) as u8,
                            (cell.bg.2 as f64 * 0.62) as u8,
                        );
                        frame.set_background(sx, sy, dark_bg);
                    }
                }
            }
        }
        for (row, line) in art.iter().enumerate() {
            for (column, ch) in line.chars().enumerate() {
                if ch == ' ' {
                    continue;
                }
                let base = sprite_cell_color(entity, row, sprite_height, column, ch, time);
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
                    if entity.kind == EntityKind::Trooper {
                        let bg = trooper_cell_bg(entity, row, sprite_height, ch, fade);
                        frame.set_cell(x, y, ch, color, bg);
                    } else if matches!(entity.kind, EntityKind::Health | EntityKind::Ammo) {
                        let existing = frame.get(x as usize, y as usize);
                        let glass_tint = match entity.kind {
                            EntityKind::Health => Rgb(54, 168, 114),
                            EntityKind::Ammo => Rgb(178, 142, 46),
                            EntityKind::Trooper => Rgb(0, 0, 0),
                        };
                        let is_half = ch == '▄' || ch == '▀';
                        let alpha = if is_half { 0.0 } else { 0.64 };
                        let blended_bg = Rgb(
                            (existing.bg.0 as f64 * (1.0 - alpha) + glass_tint.0 as f64 * alpha)
                                as u8,
                            (existing.bg.1 as f64 * (1.0 - alpha) + glass_tint.1 as f64 * alpha)
                                as u8,
                            (existing.bg.2 as f64 * (1.0 - alpha) + glass_tint.2 as f64 * alpha)
                                as u8,
                        );
                        let draw_ch = if ch == '█' { '▒' } else { ch };
                        frame.set_cell(x, y, draw_ch, color, blended_bg);
                    } else {
                        frame.set(x, y, ch, color);
                    }
                }
            }
        }
    }
}

fn floor_y_for_depth(frame: &crate::raycaster::FrameBuffer, transform_y: f64) -> i32 {
    let effective_height = (frame.height as f64).min(frame.width as f64 * 0.75);
    let wall_bottom = frame.height as f64 * 0.5 + (effective_height / transform_y.max(0.4)) * 0.5;
    (wall_bottom.round() as i32).min(frame.height as i32 - 3)
}

fn trooper_part(row: usize, sprite_height: usize) -> usize {
    if sprite_height >= 10 {
        match row {
            0..=2 => 0, // helmet
            3 => 1,     // face
            4..=7 => 2, // shirt & rifle
            _ => 4,     // pants & boots
        }
    } else {
        row * 6 / sprite_height.max(1)
    }
}

fn trooper_cell_bg(
    entity: &Entity,
    row: usize,
    sprite_height: usize,
    ch: char,
    fade: f64,
) -> Rgb {
    if !entity.alive {
        return Rgb(
            (46.0 * fade) as u8,
            (28.0 * fade) as u8,
            (24.0 * fade) as u8,
        );
    }
    if entity.muzzle_flash > 0.0 && matches!(ch, '*' | '✦') {
        return Rgb((155.0 * fade) as u8, (64.0 * fade) as u8, (18.0 * fade) as u8);
    }
    if matches!(ch, '═' | '╾') {
        return Rgb((44.0 * fade) as u8, (56.0 * fade) as u8, (34.0 * fade) as u8);
    }
    let rel_row = trooper_part(row, sprite_height);
    if rel_row == 1 {
        return Rgb(
            (196.0 * fade) as u8,
            (146.0 * fade) as u8,
            (112.0 * fade) as u8,
        );
    }
    if rel_row >= 4 && matches!(ch, '▀' | '▄') {
        return Rgb((32.0 * fade) as u8, (28.0 * fade) as u8, (24.0 * fade) as u8);
    }
    Rgb((44.0 * fade) as u8, (58.0 * fade) as u8, (34.0 * fade) as u8)
}

fn sprite_cell_color(
    entity: &Entity,
    row: usize,
    sprite_height: usize,
    column: usize,
    ch: char,
    time: f64,
) -> Rgb {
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
            if entity.muzzle_flash > 0.0 && matches!(ch, '*' | '✦') {
                return Rgb(255, 224, 72);
            }
            let camo = match (row * 3 + column) % 4 {
                0 => Rgb(84, 114, 62),  // olive green
                1 => Rgb(134, 120, 78), // khaki tan
                2 => Rgb(62, 86, 48),   // forest green
                _ => Rgb(78, 66, 46),   // earth brown
            };
            let rel_row = trooper_part(row, sprite_height);
            match rel_row {
                0 => Rgb(92, 118, 68), // camo helmet
                1 => {
                    if ch == '^' || ch == '‿' {
                        Rgb(55, 30, 22) // smug smile on human skin
                    } else if matches!(ch, 'ò' | 'ó' | 'o' | '>' | '<') {
                        Rgb(42, 26, 20) // dark eyes with built-in angry brows
                    } else if ch == '█' || ch == '(' || ch == ')' {
                        Rgb(186, 138, 104) // human face skin
                    } else {
                        Rgb(120, 74, 54) // mouth / nose
                    }
                }
                2 | 3 => {
                    if ch == '═' || ch == '╾' {
                        Rgb(205, 215, 228) // visible steel rifle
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
            if ch == '+' {
                let beat = ((time * 6.0).sin() + 1.0) * 0.5;
                if beat > 0.5 {
                    Rgb(255, 78, 78)
                } else {
                    Rgb(255, 165, 165)
                }
            } else if matches!(ch, 'ʜ' | 'ᴇ' | 'ᴀ' | 'ʟ' | 'ᴛ') {
                Rgb(245, 255, 248) // crisp small-caps "HEALTH"
            } else if ch == '[' || ch == ']' {
                Rgb(225, 255, 240)
            } else if row == 0 && column <= 2 {
                Rgb(190, 255, 224) // 3D top-left specular highlight
            } else if row + 1 == sprite_height {
                Rgb(48, 150, 102) // 3D bottom shading
            } else {
                Rgb(92, 220, 155) // translucent emerald glass
            }
        }
        EntityKind::Ammo => {
            if ch == 'i' {
                let glint = ((time * 6.0 + column as f64).sin() + 1.0) * 0.5;
                if glint > 0.5 {
                    Rgb(255, 240, 145)
                } else {
                    Rgb(255, 200, 72)
                }
            } else if matches!(ch, 'ᴀ' | 'ᴍ' | 'ᴏ') {
                Rgb(255, 248, 215) // crisp small-caps "AMMO"
            } else if ch == '[' || ch == ']' {
                Rgb(255, 232, 165)
            } else if row == 0 && column <= 2 {
                Rgb(255, 244, 175) // 3D top-left specular highlight
            } else if row + 1 == sprite_height {
                Rgb(165, 118, 34) // 3D bottom shading
            } else {
                Rgb(235, 185, 68) // translucent amber glass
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

    #[test]
    fn trooper_outside_firing_range_advances_without_shooting() {
        let mut map = crate::map::Map::test_corridor();
        for x in 1..12 {
            map.set(x, 1, crate::map::Tile::Empty);
        }
        let player = crate::player::Player::at(1.5, 1.5);
        let mut trooper = Entity::trooper(9.5, 1.5);
        trooper.attack_cooldown = 0.0;
        let mut entities = vec![trooper];
        let mut health = 100;
        let dmg = super::update_ai(&mut entities, &player, &map, 0.05, &mut health, 1);
        assert_eq!(dmg, 0);
        assert_eq!(health, 100);
        assert!(entities[0].x < 9.5);
    }

    #[test]
    fn trooper_stabs_and_kills_instantly_at_melee_range() {
        let map = crate::map::Map::test_corridor();
        let player = crate::player::Player::at(1.5, 1.5);
        let mut entities = vec![Entity::trooper(1.9, 1.5)];
        let mut health = 100;
        let dmg = super::update_ai(&mut entities, &player, &map, 0.05, &mut health, 1);
        assert_eq!(dmg, 100);
        assert_eq!(health, 0);
    }
}
