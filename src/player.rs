use crate::map::Map;

pub const PLAYER_RADIUS: f64 = 0.25;
pub const FOV_PLANE: f64 = 0.66;

#[derive(Clone, Debug)]
pub struct Player {
    pub x: f64,
    pub y: f64,
    pub dir_x: f64,
    pub dir_y: f64,
    pub plane_x: f64,
    pub plane_y: f64,
}

impl Player {
    pub fn at(x: f64, y: f64) -> Self {
        Self {
            x,
            y,
            dir_x: 1.0,
            dir_y: 0.0,
            plane_x: 0.0,
            plane_y: FOV_PLANE,
        }
    }

    pub fn move_by(&mut self, map: &Map, dx: f64, dy: f64) {
        self.move_axis(map, dx, true);
        self.move_axis(map, dy, false);
    }

    fn move_axis(&mut self, map: &Map, amount: f64, horizontal: bool) {
        let steps = (amount.abs() / 0.04).ceil().max(1.0) as usize;
        let step = amount / steps as f64;
        for _ in 0..steps {
            let (nx, ny) = if horizontal {
                (self.x + step, self.y)
            } else {
                (self.x, self.y + step)
            };
            if Self::can_occupy(map, nx, ny) {
                self.x = nx;
                self.y = ny;
            } else {
                break;
            }
        }
    }

    fn can_occupy(map: &Map, x: f64, y: f64) -> bool {
        for ox in [-PLAYER_RADIUS, PLAYER_RADIUS] {
            for oy in [-PLAYER_RADIUS, PLAYER_RADIUS] {
                if map.is_solid((x + ox).floor() as i32, (y + oy).floor() as i32) {
                    return false;
                }
            }
        }
        true
    }

    pub fn rotate(&mut self, angle: f64) {
        let (sin, cos) = angle.sin_cos();
        let (old_dir_x, old_plane_x) = (self.dir_x, self.plane_x);
        self.dir_x = self.dir_x * cos - self.dir_y * sin;
        self.dir_y = old_dir_x * sin + self.dir_y * cos;
        self.plane_x = self.plane_x * cos - self.plane_y * sin;
        self.plane_y = old_plane_x * sin + self.plane_y * cos;
    }

    pub fn strafe(&mut self, map: &Map, amount: f64) {
        self.move_by(map, -self.dir_y * amount, self.dir_x * amount);
    }

    pub fn direction_length(&self) -> f64 {
        self.dir_x.hypot(self.dir_y)
    }

    pub fn camera_plane_length(&self) -> f64 {
        self.plane_x.hypot(self.plane_y)
    }
}

#[cfg(test)]
mod tests {
    use crate::map::{Map, Tile};
    use crate::player::Player;

    #[test]
    fn movement_stops_at_walls_without_entering_solid_tiles() {
        let map = Map::test_corridor();
        let mut player = Player::at(1.5, 1.5);
        player.move_by(&map, 4.0, 0.0);
        assert!(player.x < 2.0);
        assert!(!map.is_solid(player.x.floor() as i32, player.y.floor() as i32));
    }

    #[test]
    fn brick_tech_and_closed_door_all_block_movement() {
        for tile in [Tile::Brick, Tile::Tech, Tile::Door] {
            let mut map = Map::test_corridor();
            map.set(2, 1, tile);
            map.set(3, 1, Tile::Empty);
            let mut player = Player::at(1.5, 1.5);
            player.move_by(&map, 2.0, 0.0);
            assert!(
                player.x <= 1.76,
                "tile {tile:?} should block movement, got x={}",
                player.x
            );
        }

        let mut map = Map::test_corridor();
        map.set(2, 1, Tile::OpenDoor);
        map.set(3, 1, Tile::Empty);
        let mut player = Player::at(1.5, 1.5);
        player.move_by(&map, 1.8, 0.0);
        assert!(player.x > 2.5, "open door and empty floor should be walkable");
    }

    #[test]
    fn rotation_preserves_direction_and_camera_plane_lengths() {
        let mut player = Player::at(1.5, 1.5);
        let dir_len = player.direction_length();
        let plane_len = player.camera_plane_length();
        for _ in 0..100 {
            player.rotate(0.07);
        }
        assert!((player.direction_length() - dir_len).abs() < 1e-10);
        assert!((player.camera_plane_length() - plane_len).abs() < 1e-10);
    }
}
