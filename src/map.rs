use rand::Rng;
use std::collections::VecDeque;
use std::fmt;

pub const MAP_WIDTH: usize = 24;
pub const MAP_HEIGHT: usize = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Tile {
    Empty = 0,
    Brick = 1,
    Tech = 2,
    Door = 3,
    Exit = 4,
    OpenDoor = 5,
}

impl Tile {
    pub fn from_id(id: u8) -> Self {
        match id {
            1 => Self::Brick,
            2 => Self::Tech,
            3 => Self::Door,
            4 => Self::Exit,
            5 => Self::OpenDoor,
            _ => Self::Empty,
        }
    }

    pub fn id(self) -> u8 {
        self as u8
    }

    pub fn is_solid(self) -> bool {
        matches!(self, Self::Brick | Self::Tech | Self::Door | Self::Exit)
    }
}

#[derive(Clone, Debug)]
pub struct DoorAnim {
    pub x: i32,
    pub y: i32,
    pub progress: f64,
}

#[derive(Clone, Debug)]
pub struct Map {
    tiles: Vec<Tile>,
    pub opening_doors: Vec<DoorAnim>,
}

impl Map {
    pub fn new() -> Self {
        #[rustfmt::skip]
        const LAYOUT: [&str; MAP_HEIGHT] = [
            "########################",
            "#.....#........%.......#",
            "#.....+........%.......#",
            "#.....#..##............#",
            "#.....#..##....%..%%...#",
            "###+###........%.......#",
            "#..............%.......#",
            "#...##....##........%%.#",
            "#...##....##...........#",
            "#..............###+#####",
            "#..%%%..%%%....#.......#",
            "#..............#.......#",
            "#####+######...#...##..#",
            "#..........#...#...##..#",
            "#..........#...........#",
            "#...%%.....+...........#",
            "#...%%.....#...%%%%....#",
            "#..........#...........#",
            "#..........#######+#####",
            "#..##..................#",
            "#..##......%%%.........#",
            "#..........%%%.......E.#",
            "#......................#",
            "########################",
        ];

        let mut map = Self {
            tiles: vec![Tile::Empty; MAP_WIDTH * MAP_HEIGHT],
            opening_doors: Vec::new(),
        };
        for (y, row) in LAYOUT.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                let tile = match ch {
                    '#' => Tile::Brick,
                    '%' => Tile::Tech,
                    '+' => Tile::Door,
                    'E' => Tile::Exit,
                    _ => Tile::Empty,
                };
                map.set(x as i32, y as i32, tile);
            }
        }
        map
    }

    pub fn test_corridor() -> Self {
        let mut map = Self {
            tiles: vec![Tile::Brick; MAP_WIDTH * MAP_HEIGHT],
            opening_doors: Vec::new(),
        };
        map.set(1, 1, Tile::Empty);
        map
    }

    pub fn tile_at(&self, x: i32, y: i32) -> Tile {
        if x < 0 || y < 0 || x >= MAP_WIDTH as i32 || y >= MAP_HEIGHT as i32 {
            return Tile::Brick;
        }
        self.tiles[y as usize * MAP_WIDTH + x as usize]
    }

    pub fn is_solid(&self, x: i32, y: i32) -> bool {
        self.tile_at(x, y).is_solid()
    }

    pub fn set(&mut self, x: i32, y: i32, tile: Tile) {
        if x >= 0 && y >= 0 && x < MAP_WIDTH as i32 && y < MAP_HEIGHT as i32 {
            self.tiles[y as usize * MAP_WIDTH + x as usize] = tile;
        }
    }

    pub fn find_door_in_reach(&self, x: f64, y: f64, dir_x: f64, dir_y: f64) -> Option<(i32, i32)> {
        for step in [0.5, 1.0, 1.5, 2.0, 2.5] {
            let tx = (x + dir_x * step).floor() as i32;
            let ty = (y + dir_y * step).floor() as i32;
            if self.tile_at(tx, ty) == Tile::Door {
                return Some((tx, ty));
            }
        }
        let (cx, cy) = (x.floor() as i32, y.floor() as i32);
        let mut best: Option<(f64, (i32, i32))> = None;
        for oy in -2..=2 {
            for ox in -2..=2 {
                let (tx, ty) = (cx + ox, cy + oy);
                if self.tile_at(tx, ty) == Tile::Door {
                    let dist = ((tx as f64 + 0.5) - x).hypot((ty as f64 + 0.5) - y);
                    if dist <= 2.2 && best.is_none_or(|(best_dist, _)| dist < best_dist) {
                        best = Some((dist, (tx, ty)));
                    }
                }
            }
        }
        best.map(|(_, coords)| coords)
    }

    pub fn open_door_near(&mut self, x: f64, y: f64, dir_x: f64, dir_y: f64) -> bool {
        if let Some((tx, ty)) = self.find_door_in_reach(x, y, dir_x, dir_y) {
            if !self.opening_doors.iter().any(|d| d.x == tx && d.y == ty) {
                self.opening_doors.push(DoorAnim {
                    x: tx,
                    y: ty,
                    progress: 0.01,
                });
            }
            return true;
        }
        false
    }

    pub fn update_doors(&mut self, dt: f64) {
        let mut finished = Vec::new();
        for (idx, door) in self.opening_doors.iter_mut().enumerate() {
            door.progress += dt * 2.2;
            if door.progress >= 1.0 {
                self.tiles[door.y as usize * MAP_WIDTH + door.x as usize] = Tile::OpenDoor;
                finished.push(idx);
            }
        }
        for idx in finished.into_iter().rev() {
            self.opening_doors.remove(idx);
        }
    }

    pub fn door_open_progress(&self, x: i32, y: i32) -> f64 {
        self.opening_doors
            .iter()
            .find(|d| d.x == x && d.y == y)
            .map(|d| d.progress.clamp(0.0, 1.0))
            .unwrap_or(0.0)
    }

    pub fn tiles(&self) -> &[Tile] {
        &self.tiles
    }

    pub fn generate_level(level: usize) -> (Self, Vec<(f64, f64)>, Vec<(f64, f64)>, Vec<(f64, f64)>) {
        let mut rng = rand::rng();
        let mut map = Self {
            tiles: vec![Tile::Empty; MAP_WIDTH * MAP_HEIGHT],
            opening_doors: Vec::new(),
        };
        for x in 0..MAP_WIDTH as i32 {
            map.set(x, 0, Tile::Brick);
            map.set(x, (MAP_HEIGHT - 1) as i32, Tile::Brick);
        }
        for y in 0..MAP_HEIGHT as i32 {
            map.set(0, y, Tile::Brick);
            map.set((MAP_WIDTH - 1) as i32, y, Tile::Brick);
        }

        // Randomized sector divider walls with blue steel doors
        let wall_count = 5 + (level / 3).min(4);
        for _ in 0..wall_count {
            let horizontal = rng.random_bool(0.5);
            let wall_tile = if rng.random_bool(0.65) {
                Tile::Brick
            } else {
                Tile::Tech
            };
            let len = rng.random_range(4..=8);
            if horizontal {
                let y = rng.random_range(5..19);
                let x0 = rng.random_range(2..(MAP_WIDTH as i32 - len - 1));
                let door_offset = rng.random_range(1..len - 1);
                for dx in 0..len {
                    let x = x0 + dx;
                    if !in_safe_zone(x, y) {
                        map.set(x, y, if dx == door_offset { Tile::Door } else { wall_tile });
                    }
                }
            } else {
                let x = rng.random_range(5..19);
                let y0 = rng.random_range(2..(MAP_HEIGHT as i32 - len - 1));
                let door_offset = rng.random_range(1..len - 1);
                for dy in 0..len {
                    let y = y0 + dy;
                    if !in_safe_zone(x, y) {
                        map.set(x, y, if dy == door_offset { Tile::Door } else { wall_tile });
                    }
                }
            }
        }

        // Randomized tactical cover pillars
        let pillar_count = 7 + (level / 2).min(8);
        for _ in 0..pillar_count {
            let px = rng.random_range(3..20);
            let py = rng.random_range(3..20);
            if in_safe_zone(px, py) {
                continue;
            }
            let tile = if rng.random_bool(0.55) {
                Tile::Brick
            } else {
                Tile::Tech
            };
            map.set(px, py, tile);
            if rng.random_bool(0.45) && !in_safe_zone(px + 1, py) {
                map.set(px + 1, py, tile);
            }
        }

        // Guarantee at least one door near the starting room for interaction
        if map.tile_at(5, 2) == Tile::Empty {
            map.set(5, 1, Tile::Brick);
            map.set(5, 2, Tile::Door);
            map.set(5, 3, Tile::Brick);
        }
        map.set(21, 21, Tile::Exit);

        // Ensure (21, 21) is reachable from (2, 2) through Empty/Door/Exit
        if !map.is_reachable(2, 2, 21, 21) {
            for x in 2..=21 {
                if map.tile_at(x, 2) == Tile::Brick || map.tile_at(x, 2) == Tile::Tech {
                    map.set(x, 2, Tile::Empty);
                }
            }
            for y in 2..=21 {
                if map.tile_at(21, y) == Tile::Brick || map.tile_at(21, y) == Tile::Tech {
                    map.set(21, y, Tile::Empty);
                }
            }
            map.set(21, 21, Tile::Exit);
        }

        // Gather candidate empty floor tiles for enemies & pickups
        let mut candidates: Vec<(i32, i32)> = Vec::new();
        for y in 1..(MAP_HEIGHT as i32 - 1) {
            for x in 1..(MAP_WIDTH as i32 - 1) {
                if map.tile_at(x, y) == Tile::Empty {
                    let dist = ((x as f64 + 0.5) - 2.5).hypot((y as f64 + 0.5) - 2.5);
                    if dist >= 5.5 {
                        candidates.push((x, y));
                    }
                }
            }
        }
        // Fisher-Yates shuffle
        for i in (1..candidates.len()).rev() {
            let j = rng.random_range(0..=i);
            candidates.swap(i, j);
        }

        let target_enemies = 1 + level;
        let mut troopers: Vec<(f64, f64)> = Vec::new();
        for &(x, y) in &candidates {
            if troopers.len() >= target_enemies {
                break;
            }
            let pos = (x as f64 + 0.5, y as f64 + 0.5);
            if troopers
                .iter()
                .all(|&(ex, ey)| (ex - pos.0).hypot(ey - pos.1) >= 2.0)
            {
                troopers.push(pos);
            }
        }

        let mut health_packs: Vec<(f64, f64)> = Vec::new();
        let mut ammo_boxes: Vec<(f64, f64)> = Vec::new();
        let target_pickups = 2 + level / 2;
        for &(x, y) in &candidates {
            let pos = (x as f64 + 0.5, y as f64 + 0.5);
            if troopers
                .iter()
                .any(|&(ex, ey)| (ex - pos.0).hypot(ey - pos.1) < 1.2)
            {
                continue;
            }
            if health_packs.len() < target_pickups {
                health_packs.push(pos);
            } else if ammo_boxes.len() < target_pickups {
                ammo_boxes.push(pos);
            } else {
                break;
            }
        }

        (map, troopers, health_packs, ammo_boxes)
    }

    pub fn is_reachable(&self, sx: i32, sy: i32, gx: i32, gy: i32) -> bool {
        let mut visited = vec![false; MAP_WIDTH * MAP_HEIGHT];
        let mut queue = VecDeque::new();
        queue.push_back((sx, sy));
        visited[sy as usize * MAP_WIDTH + sx as usize] = true;
        while let Some((x, y)) = queue.pop_front() {
            if x == gx && y == gy {
                return true;
            }
            for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if nx < 0 || ny < 0 || nx >= MAP_WIDTH as i32 || ny >= MAP_HEIGHT as i32 {
                    continue;
                }
                let idx = ny as usize * MAP_WIDTH + nx as usize;
                if visited[idx] {
                    continue;
                }
                let tile = self.tile_at(nx, ny);
                if matches!(tile, Tile::Empty | Tile::Door | Tile::OpenDoor | Tile::Exit) {
                    visited[idx] = true;
                    queue.push_back((nx, ny));
                }
            }
        }
        false
    }
}

fn in_safe_zone(x: i32, y: i32) -> bool {
    (x <= 4 && y <= 4) || (x >= 19 && y >= 19)
}

impl Default for Map {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for Map {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for y in 0..MAP_HEIGHT {
            for x in 0..MAP_WIDTH {
                let glyph = match self.tile_at(x as i32, y as i32) {
                    Tile::Empty => ' ',
                    Tile::Brick => '#',
                    Tile::Tech => '%',
                    Tile::Door => '+',
                    Tile::OpenDoor => '_',
                    Tile::Exit => 'E',
                };
                write!(f, "{glyph}")?;
            }
            if y + 1 < MAP_HEIGHT {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Map, Tile};

    #[test]
    fn open_door_near_opens_door_two_tiles_ahead() {
        let mut map = Map::test_corridor();
        map.set(2, 1, Tile::Empty);
        map.set(3, 1, Tile::Door);
        assert!(map.open_door_near(1.5, 1.5, 1.0, 0.0));
        map.update_doors(1.0);
        assert_eq!(map.tile_at(3, 1), Tile::OpenDoor);
    }

    #[test]
    fn generated_levels_scale_enemies_and_are_reachable() {
        for level in 1..=20 {
            let (map, troopers, _, _) = Map::generate_level(level);
            assert_eq!(troopers.len(), 1 + level);
            assert_eq!(map.tile_at(21, 21), Tile::Exit);
            assert!(map.is_reachable(2, 2, 21, 21));
        }
    }
}
