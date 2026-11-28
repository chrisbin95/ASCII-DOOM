use crate::hud::{draw_legend, draw_minimap, draw_status, text};
use crate::map::{Map, Tile};
use crate::player::Player;
use crate::raycaster::{render_world, FrameBuffer, Rgb};
use crate::sprites::{render_entities, update_ai, Entity, EntityKind};
use crate::weapon::{draw_weapon, Weapon};

pub const MAX_LEVELS: usize = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameMode {
    Title,
    Playing,
    GameOver,
    Complete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Start,
    Restart,
    Forward,
    Back,
    StrafeLeft,
    StrafeRight,
    TurnLeft,
    TurnRight,
    Fire,
    Interact,
    Other,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Controls {
    pub forward: bool,
    pub back: bool,
    pub left: bool,
    pub right: bool,
    pub turn_left: bool,
    pub turn_right: bool,
}

pub struct Game {
    pub mode: GameMode,
    pub map: Map,
    pub player: Player,
    pub entities: Vec<Entity>,
    pub weapon: Weapon,
    pub health: i32,
    pub kills: usize,
    pub level: usize,
    pub prompt: String,
    pub damage_flash: f64,
    pub pickup_flash: f64,
    pub pickup_color: Rgb,
    pub hit_marker: f64,
    pub bob_phase: f64,
    pub time: f64,
    pub toxic_cooldown: f64,
    pub exit_timer: Option<f64>,
    pub death_anim: f64,
}

fn build_level(level: usize) -> (Map, Vec<Entity>) {
    let (map, troopers, health_packs, ammo_boxes) = Map::generate_level(level);
    let mut entities = Vec::with_capacity(troopers.len() + health_packs.len() + ammo_boxes.len());
    for (x, y) in troopers {
        entities.push(Entity::trooper_for_level(x, y, level));
    }
    for (x, y) in health_packs {
        entities.push(Entity::pickup(EntityKind::Health, x, y));
    }
    for (x, y) in ammo_boxes {
        entities.push(Entity::pickup(EntityKind::Ammo, x, y));
    }
    (map, entities)
}

impl Game {
    pub fn new() -> Self {
        let (map, entities) = build_level(1);
        Self {
            mode: GameMode::Title,
            map,
            player: Player::at(2.5, 2.5),
            entities,
            weapon: Weapon::default(),
            health: 100,
            kills: 0,
            level: 1,
            prompt: "WASD MOVE   ARROWS TURN   SPACE FIRE   E USE   R RESTART".to_string(),
            damage_flash: 0.0,
            pickup_flash: 0.0,
            pickup_color: Rgb(36, 98, 52),
            hit_marker: 0.0,
            bob_phase: 0.0,
            time: 0.0,
            toxic_cooldown: 0.35,
            exit_timer: None,
            death_anim: 0.0,
        }
    }

    pub fn input(&mut self, action: Action) {
        match self.mode {
            GameMode::Title => {
                if action == Action::Start || action == Action::Forward || action == Action::Fire {
                    self.mode = GameMode::Playing;
                    self.prompt = "FIND THE EXIT  |  E OPENS BLUE DOORS".to_string();
                    if action == Action::Forward {
                        self.input_playing(Action::Forward);
                    }
                    if action == Action::Fire {
                        self.input_playing(Action::Fire);
                    }
                }
                if action == Action::Restart {
                    *self = Self::new();
                }
            }
            GameMode::GameOver | GameMode::Complete => {
                if action == Action::Restart || action == Action::Start {
                    *self = Self::new();
                }
            }
            GameMode::Playing => {
                if action == Action::Restart {
                    *self = Self::new();
                    self.mode = GameMode::Playing;
                } else if self.exit_timer.is_none() {
                    self.input_playing(action);
                }
            }
        }
    }

    pub fn apply_controls(&mut self, controls: Controls, dt: f64) {
        if self.mode == GameMode::Title {
            if controls.forward
                || controls.back
                || controls.left
                || controls.right
                || controls.turn_left
                || controls.turn_right
            {
                self.mode = GameMode::Playing;
                self.prompt = "FIND THE EXIT  |  E OPENS BLUE DOORS".to_string();
            } else {
                return;
            }
        }
        if self.mode != GameMode::Playing || self.exit_timer.is_some() {
            return;
        }
        let dt = dt.clamp(0.0, 0.05);
        let forward = controls.forward as i8 as f64 - controls.back as i8 as f64;
        let strafe = controls.right as i8 as f64 - controls.left as i8 as f64;
        let moving = forward != 0.0 || strafe != 0.0;
        let length = forward.hypot(strafe).max(1.0);
        let distance = 3.2 * dt / length;
        self.player.move_by(
            &self.map,
            (self.player.dir_x * forward - self.player.dir_y * strafe) * distance,
            (self.player.dir_y * forward + self.player.dir_x * strafe) * distance,
        );
        if moving {
            self.bob_phase += dt * 10.0;
        }
        let turn = controls.turn_right as i8 as f64 - controls.turn_left as i8 as f64;
        self.player.rotate(turn * 2.4 * dt);
    }

    fn input_playing(&mut self, action: Action) {
        match action {
            Action::Forward => self.player.move_by(
                &self.map,
                self.player.dir_x * 0.24,
                self.player.dir_y * 0.24,
            ),
            Action::Back => self.player.move_by(
                &self.map,
                -self.player.dir_x * 0.19,
                -self.player.dir_y * 0.19,
            ),
            Action::StrafeLeft => self.player.strafe(&self.map, -0.19),
            Action::StrafeRight => self.player.strafe(&self.map, 0.19),
            Action::TurnLeft => self.player.rotate(-0.12),
            Action::TurnRight => self.player.rotate(0.12),
            Action::Fire => {
                let was_alive: Vec<bool> =
                    self.entities.iter().map(|entity| entity.alive).collect();
                if self
                    .weapon
                    .fire(&self.player, &mut self.entities, &self.map)
                    .is_some()
                {
                    self.hit_marker = 0.18;
                    let mut killed = false;
                    for (index, entity) in self.entities.iter().enumerate() {
                        if was_alive.get(index).copied().unwrap_or(false) && !entity.alive {
                            self.kills += 1;
                            killed = true;
                        }
                    }
                    self.prompt = if killed {
                        "HOSTILE ELIMINATED!".to_string()
                    } else {
                        "DIRECT HIT!  KEEP MOVING.".to_string()
                    };
                } else if self.weapon.ammo == 0 {
                    self.prompt = "OUT OF AMMO!  FIND A YELLOW PICKUP.".to_string();
                }
            }
            Action::Interact => {
                let exit_x = 21.5;
                let exit_y = 21.5;
                if (self.player.x - exit_x).hypot(self.player.y - exit_y) < 1.2 {
                    self.exit_timer = Some(0.0);
                    self.prompt = "ELEVATOR ENGAGED...".to_string();
                } else if self.map.open_door_near(
                    self.player.x,
                    self.player.y,
                    self.player.dir_x,
                    self.player.dir_y,
                ) {
                    self.prompt = "DOOR OPENED".to_string();
                } else {
                    self.prompt = "NO DOOR IN REACH.  FIND THE EXIT (E).".to_string();
                }
            }
            _ => {}
        }
    }

    pub fn tick(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 0.05);
        self.time += dt;
        if self.mode == GameMode::GameOver {
            self.death_anim = (self.death_anim + dt).min(1.5);
            return;
        }
        if self.mode != GameMode::Playing {
            return;
        }
        if let Some(elapsed) = self.exit_timer {
            let next = elapsed + dt;
            if next >= 0.75 {
                self.exit_timer = None;
                if self.level < MAX_LEVELS {
                    self.level += 1;
                    let (map, entities) = build_level(self.level);
                    self.map = map;
                    self.entities = entities;
                    self.player = Player::at(2.5, 2.5);
                    self.weapon.ammo = self.weapon.ammo.max(16);
                    self.health = self.health.max(50);
                    self.toxic_cooldown = 0.35;
                    self.prompt = format!(
                        "SECTOR {:02} — {} HOSTILES DETECTED",
                        self.level,
                        1 + self.level
                    );
                } else {
                    self.mode = GameMode::Complete;
                    self.prompt = "ALL 20 SECTORS CLEARED!".to_string();
                }
            } else {
                self.exit_timer = Some(next);
            }
            return;
        }
        self.damage_flash = (self.damage_flash - dt).max(0.0);
        self.pickup_flash = (self.pickup_flash - dt).max(0.0);
        self.hit_marker = (self.hit_marker - dt).max(0.0);
        self.map.update_doors(dt);
        self.weapon.update(dt);
        let damage = update_ai(
            &mut self.entities,
            &self.player,
            &self.map,
            dt,
            &mut self.health,
            self.level,
        );
        if damage > 0 {
            self.damage_flash = 0.25;
            self.prompt = if self.health == 0 && damage >= 25 {
                "STABBED IN CLOSE QUARTERS!".to_string()
            } else {
                format!("UNDER FIRE! -{damage} HP")
            };
        }
        if near_toxic_wall(&self.map, self.player.x, self.player.y) {
            self.toxic_cooldown = (self.toxic_cooldown - dt).max(0.0);
            if self.toxic_cooldown == 0.0 {
                self.health = (self.health - 5).max(0);
                self.toxic_cooldown = 0.9;
                self.damage_flash = 0.18;
                self.prompt = "TOXIC FUMES! -5 HP".to_string();
            }
        } else {
            self.toxic_cooldown = 0.35;
        }
        self.collect_pickups();
        if self
            .map
            .find_door_in_reach(
                self.player.x,
                self.player.y,
                self.player.dir_x,
                self.player.dir_y,
            )
            .is_some()
        {
            if self.prompt == "FIND THE EXIT  |  E OPENS BLUE DOORS"
                || self.prompt == "NO DOOR IN REACH.  FIND THE EXIT (E)."
            {
                self.prompt = "PRESS [E] TO OPEN DOOR".to_string();
            }
        } else if self.prompt == "PRESS [E] TO OPEN DOOR" {
            self.prompt = "FIND THE EXIT  |  E OPENS BLUE DOORS".to_string();
        }
        if self.health <= 0 {
            self.mode = GameMode::GameOver;
            self.prompt = "YOU DIED. PRESS R TO RESTART.".to_string();
        }
        if self
            .map
            .tile_at(self.player.x.floor() as i32, self.player.y.floor() as i32)
            == Tile::Exit
            || (self.player.x - 21.5).hypot(self.player.y - 21.5) < 1.15
        {
            self.exit_timer = Some(0.0);
            self.prompt = "ELEVATOR ENGAGED...".to_string();
        }
    }

    fn collect_pickups(&mut self) {
        for entity in self
            .entities
            .iter_mut()
            .filter(|e| e.alive && e.kind != EntityKind::Trooper)
        {
            if (self.player.x - entity.x).hypot(self.player.y - entity.y) < 0.62 {
                match entity.kind {
                    EntityKind::Health => {
                        if self.health >= 100 {
                            continue;
                        }
                        self.health = (self.health + 35).min(100);
                        self.pickup_color = Rgb(36, 98, 52);
                        self.prompt = "HEALTH +35".to_string();
                    }
                    EntityKind::Ammo => {
                        self.weapon.ammo += 8;
                        self.pickup_color = Rgb(148, 122, 26);
                        self.prompt = "AMMO +8".to_string();
                    }
                    EntityKind::Trooper => {}
                }
                self.pickup_flash = 0.22;
                entity.alive = false;
            }
        }
    }

    pub fn render(&self, width: usize, height: usize) -> FrameBuffer {
        let (mut frame, z_buffer) = render_world(&self.map, &self.player, width, height, self.time);
        if self.weapon.recoil > 0.65 {
            let flash = ((self.weapon.recoil - 0.65) / 0.35).clamp(0.0, 1.0);
            for y in 0..frame.height {
                for x in 0..frame.width {
                    if z_buffer[x] < 5.5 {
                        let cell = frame.get(x, y);
                        let boost = flash * (1.0 - z_buffer[x] / 5.5);
                        frame.set_cell(
                            x as i32,
                            y as i32,
                            cell.ch,
                            Rgb(
                                cell.fg.0.saturating_add((36.0 * boost) as u8),
                                cell.fg.1.saturating_add((24.0 * boost) as u8),
                                cell.fg.2.saturating_add((8.0 * boost) as u8),
                            ),
                            Rgb(
                                cell.bg.0.saturating_add((22.0 * boost) as u8),
                                cell.bg.1.saturating_add((14.0 * boost) as u8),
                                cell.bg.2.saturating_add((4.0 * boost) as u8),
                            ),
                        );
                    }
                }
            }
        }
        render_entities(
            &mut frame,
            &z_buffer,
            &self.player,
            &self.entities,
            self.time,
            self.health <= 0,
        );
        draw_weapon(&mut frame, self.weapon.recoil, self.bob_phase, self.hit_marker);
        if self.damage_flash > 0.0 {
            let edge_bg = Rgb(115, 22, 22);
            for x in 0..frame.width as i32 {
                frame.set_background(x, 0, edge_bg);
            }
            for y in 0..frame.height as i32 {
                frame.set_background(0, y, edge_bg);
                frame.set_background(frame.width as i32 - 1, y, edge_bg);
            }
        } else if self.pickup_flash > 0.0 {
            let edge_bg = self.pickup_color;
            for x in 0..frame.width as i32 {
                frame.set_background(x, 0, edge_bg);
            }
            for y in 0..frame.height as i32 {
                frame.set_background(0, y, edge_bg);
                frame.set_background(frame.width as i32 - 1, y, edge_bg);
            }
        }
        if let Some(elapsed) = self.exit_timer {
            let progress = (elapsed / 0.75).clamp(0.0, 1.0);
            let rows = ((frame.height as f64) * progress * 0.5).round() as i32;
            for y in 0..rows {
                for x in 0..frame.width as i32 {
                    frame.set_cell(x, y, '▓', Rgb(255, 220, 74), Rgb(64, 52, 16));
                    let by = frame.height as i32 - 1 - y;
                    frame.set_cell(x, by, '▓', Rgb(255, 220, 74), Rgb(64, 52, 16));
                }
            }
        }
        draw_legend(&mut frame);
        draw_minimap(&mut frame, &self.map, &self.player, &self.entities);
        draw_status(
            &mut frame,
            self.health,
            self.weapon.ammo,
            self.kills,
            self.level,
            &self.prompt,
            self.damage_flash,
        );
        match self.mode {
            GameMode::Title => self.draw_title_screen(&mut frame),
            GameMode::GameOver => {
                self.draw_blood_splatter(&mut frame);
                self.draw_overlay(
                    &mut frame,
                    "YOU ARE DEAD",
                    "PRESS R TO RESTART",
                    "HOSTILES SECURED THE SECTOR",
                    Rgb(255, 82, 65),
                );
            }
            GameMode::Complete => self.draw_overlay(
                &mut frame,
                "ALL 20 SECTORS CLEARED",
                "PRESS R TO PLAY AGAIN",
                "YOU CONQUERED THE FACILITY",
                Rgb(255, 220, 93),
            ),
            GameMode::Playing => {}
        }
        frame
    }

    fn draw_title_screen(&self, frame: &mut FrameBuffer) {
        let logo: &[&str] = if frame.width >= 44 {
            &[
                "██████╗  ██████╗  ██████╗ ███╗   ███╗",
                "██╔══██╗██╔═══██╗██╔═══██╗████╗ ████║",
                "██║  ██║██║   ██║██║   ██║██╔████╔██║",
                "██║  ██║██║   ██║██║   ██║██║╚██╔╝██║",
                "██████╔╝╚██████╔╝╚██████╔╝██║ ╚═╝ ██║",
                "╚═════╝  ╚═════╝  ╚═════╝ ╚═╝     ╚═╝",
            ]
        } else {
            &[
                "█▀▄ █▀█ █▀█ █▄█",
                "█ █ █ █ █ █ █ █",
                "▀▀  ▀▀▀ ▀▀▀ ▀ ▀",
            ]
        };
        let palette = [
            Rgb(255, 230, 72),
            Rgb(255, 195, 52),
            Rgb(255, 145, 38),
            Rgb(242, 92, 34),
            Rgb(218, 46, 36),
            Rgb(165, 28, 28),
        ];
        let max_width = frame.width.saturating_sub(4).max(12);
        let sub_lines: Vec<String> = [
            "PRESS ENTER OR W TO DEPLOY",
            "WASD MOVE  |  ARROWS TURN  |  SPACE FIRE  |  E USE",
        ]
        .iter()
        .flat_map(|s| wrap_line(s, max_width))
        .collect();

        let total_rows = logo.len() + 1 + sub_lines.len() * 2;
        let top_y = ((frame.height as i32 - total_rows as i32) / 2).max(2);
        let backdrop = Rgb(16, 12, 12);

        for (r, line) in logo.iter().enumerate() {
            let line_w = line.chars().count() as i32;
            let start_x = ((frame.width as i32 - line_w) / 2).max(0);
            let y = top_y + r as i32;
            let fg = palette[r.min(palette.len() - 1)];
            for (c, ch) in line.chars().enumerate() {
                if ch != ' ' {
                    frame.set_cell(start_x + c as i32, y, ch, fg, backdrop);
                }
            }
        }

        let sub_start_y = top_y + logo.len() as i32 + 2;
        for (idx, line) in sub_lines.iter().enumerate() {
            let x = ((frame.width as i32 - line.chars().count() as i32) / 2).max(0);
            let y = sub_start_y + idx as i32 * 2;
            let color = if idx == 0 {
                Rgb(255, 224, 120)
            } else {
                Rgb(224, 220, 208)
            };
            text(frame, x, y, line, color);
        }
    }

    fn draw_blood_splatter(&self, frame: &mut FrameBuffer) {
        let t = (self.death_anim / 1.0).clamp(0.2, 1.0);
        let max_y = frame.height.saturating_sub(3);
        let blood_fg = Rgb(188, 28, 30);
        let blood_dark = Rgb(122, 18, 22);

        // Subtle sparse drips from the top edge
        for x in (0..frame.width).step_by(3) {
            let max_drip = (1 + ((x * 13 + 5) % 4)).min(max_y / 4);
            let drip_len = ((max_drip as f64) * t).round() as usize;
            for y in 0..drip_len {
                let existing = frame.get(x, y);
                let bg = Rgb(
                    existing.bg.0.saturating_add(26),
                    existing.bg.1.saturating_sub(4),
                    existing.bg.2.saturating_sub(4),
                );
                let ch = if y + 1 == drip_len { '·' } else { '│' };
                frame.set_cell(x as i32, y as i32, ch, blood_fg, bg);
            }
        }

        // Light corner/edge splatter accents
        let burst = (self.death_anim / 0.45).clamp(0.3, 1.0);
        for (i, &(cx, cy)) in [(0.14, 0.22), (0.86, 0.20), (0.16, 0.72), (0.84, 0.72)]
            .iter()
            .enumerate()
        {
            let ox = (frame.width as f64 * cx) as i32;
            let oy = (max_y as f64 * cy) as i32;
            for k in 0..5 {
                let angle = (k as f64) * 1.2 + (i as f64) * 0.9;
                let dist = (1.0 + (k % 3) as f64) * burst;
                let sx = ox + (angle.cos() * dist * 1.4).round() as i32;
                let sy = oy + (angle.sin() * dist * 0.7).round() as i32;
                if sx >= 0 && (sx as usize) < frame.width && sy >= 0 && (sy as usize) < max_y {
                    let ch = if k == 0 { '*' } else { '·' };
                    let fg = if k % 2 == 0 { blood_fg } else { blood_dark };
                    frame.set(sx, sy, ch, fg);
                }
            }
        }
    }

    fn draw_overlay(
        &self,
        frame: &mut FrameBuffer,
        title: &str,
        line2: &str,
        line3: &str,
        color: Rgb,
    ) {
        let max_width = frame.width.saturating_sub(4).max(12);
        let mut lines: Vec<(String, Rgb)> = Vec::new();
        for (offset, raw) in [title, line2, line3].iter().enumerate() {
            let line_color = if offset == 0 {
                color
            } else {
                Rgb(224, 220, 208)
            };
            for chunk in wrap_line(raw, max_width) {
                lines.push((chunk, line_color));
            }
        }
        let start_y = (frame.height as i32 - lines.len() as i32 * 2) / 2;
        for (idx, (line, line_color)) in lines.iter().enumerate() {
            let x = (frame.width as i32 - line.chars().count() as i32) / 2;
            let y = (start_y + idx as i32 * 2).max(1);
            text(frame, x.max(0), y, line, *line_color);
        }
    }
}

fn near_toxic_wall(map: &Map, x: f64, y: f64) -> bool {
    let cx = x.floor() as i32;
    let cy = y.floor() as i32;
    for ty in (cy - 1)..=(cy + 1) {
        for tx in (cx - 1)..=(cx + 1) {
            if map.tile_at(tx, ty) == Tile::Tech {
                let dx = (tx as f64 - x).max(0.0).max(x - (tx + 1) as f64);
                let dy = (ty as f64 - y).max(0.0).max(y - (ty + 1) as f64);
                if dx.hypot(dy) < 0.35 {
                    return true;
                }
            }
        }
    }
    false
}

fn wrap_line(input: &str, max_width: usize) -> Vec<String> {
    if input.chars().count() <= max_width {
        return vec![input.to_string()];
    }
    let mut out = Vec::new();
    let mut current = String::new();
    for word in input.split_whitespace() {
        let next_len = if current.is_empty() {
            word.chars().count()
        } else {
            current.chars().count() + 1 + word.chars().count()
        };
        if next_len > max_width && !current.is_empty() {
            out.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::{near_toxic_wall, Action, Controls, Game, GameMode};
    use crate::map::{Map, Tile};

    #[test]
    fn title_screen_starts_game_on_enter_action() {
        let mut game = Game::new();
        game.input(Action::Start);
        assert_eq!(game.mode, GameMode::Playing);
    }

    #[test]
    fn completed_game_restarts_into_title_state() {
        let mut game = Game::new();
        game.mode = GameMode::Complete;
        game.input(Action::Restart);
        assert_eq!(game.mode, GameMode::Title);
        assert_eq!(game.health, 100);
        assert_eq!(game.kills, 0);
    }

    #[test]
    fn held_movement_is_independent_of_frame_partitioning() {
        let controls = Controls {
            forward: true,
            ..Controls::default()
        };
        let mut single = Game::new();
        let mut split = Game::new();
        single.apply_controls(controls, 0.05);
        split.apply_controls(controls, 0.025);
        split.apply_controls(controls, 0.025);
        assert!((single.player.x - split.player.x).abs() < 1e-9);
        assert!((single.player.y - split.player.y).abs() < 1e-9);
    }

    #[test]
    fn toxic_wall_only_damages_within_tight_proximity() {
        let mut map = Map::test_corridor();
        map.set(2, 1, Tile::Empty);
        map.set(3, 1, Tile::Empty);
        map.set(4, 1, Tile::Tech);
        assert!(near_toxic_wall(&map, 3.75, 1.5));
        assert!(!near_toxic_wall(&map, 2.5, 1.5));
    }

    #[test]
    fn level_progression_advances_up_to_twenty_and_completes_after_level_twenty() {
        let mut game = Game::new();
        game.mode = GameMode::Playing;
        for expected in 2..=20 {
            game.exit_timer = Some(0.75);
            game.tick(0.01);
            assert_eq!(game.level, expected);
            assert_eq!(game.mode, GameMode::Playing);
        }
        game.exit_timer = Some(0.75);
        game.tick(0.01);
        assert_eq!(game.mode, GameMode::Complete);
    }
}
