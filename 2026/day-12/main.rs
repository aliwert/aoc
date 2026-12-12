use rustc_hash::{FxHashMap, FxHashSet};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, VecDeque};
use std::fs;

const DIRECTIONS: [(i64, i64); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

#[derive(Clone)]
struct Map {
    cells: Vec<u8>,
    w: i64,
    h: i64,
}

impl Map {
    fn new(input: &str) -> Self {
        let lines: Vec<&str> = input.lines().collect();

        Self {
            w: lines[0].len() as i64,
            h: lines.len() as i64,
            cells: lines.iter().flat_map(|line| line.bytes()).collect(),
        }
    }

    fn inside(&self, x: i64, y: i64) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h
    }

    fn at(&self, x: i64, y: i64) -> u8 {
        self.cells[(y * self.w + x) as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Left,
    Right,
    Up,
    Down,
}

struct Path {
    distance: u64,
    direction: Direction,
    position: (i64, i64),
}

struct Room {
    id: u8,
    layout: Map,
    pattern: Map,
    left: FxHashMap<(i64, i64), Vec<Path>>,
    right: FxHashMap<(i64, i64), Vec<Path>>,
    top: FxHashMap<(i64, i64), Vec<Path>>,
    bottom: FxHashMap<(i64, i64), Vec<Path>>,
}

impl Room {
    fn exits(&self, direction: Direction) -> &FxHashMap<(i64, i64), Vec<Path>> {
        match direction {
            Direction::Left => &self.left,
            Direction::Right => &self.right,
            Direction::Up => &self.top,
            Direction::Down => &self.bottom,
        }
    }
}

fn find_paths(start: (i64, i64), map: &Map) -> Vec<Path> {
    let mut queue = VecDeque::new();
    let mut visited = FxHashSet::default();
    let mut paths = Vec::new();

    queue.push_back((start, 0));
    visited.insert(start);

    while let Some((position, distance)) = queue.pop_front() {
        let (x, y) = position;

        if distance > 1 {
            let exit = if y == -1 {
                Some(Direction::Down)
            } else if y == map.h {
                Some(Direction::Up)
            } else if x == -1 {
                Some(Direction::Right)
            } else if x == map.w {
                Some(Direction::Left)
            } else {
                None
            };

            if let Some(direction) = exit {
                paths.push(Path {
                    distance,
                    direction,
                    position,
                });
                continue;
            }
        } else if !map.inside(x, y) {
            continue;
        }

        for (dx, dy) in DIRECTIONS {
            let next = (x + dx, y + dy);

            if (!map.inside(next.0, next.1) || map.at(next.0, next.1) != b'#')
                && visited.insert(next)
            {
                queue.push_back((next, distance + 1));
            }
        }
    }

    paths
}

fn recursive_paths(
    room_pos: (i64, i64),
    start: (i64, i64),
    direction: Direction,
    map: &Map,
    rooms: &FxHashMap<u8, Room>,
    width: i64,
    height: i64,
) -> Vec<Path> {
    let mut queue = VecDeque::new();
    let mut visited = FxHashSet::default();
    let mut result = Vec::new();

    queue.push_back((0u64, room_pos, start, direction));
    visited.insert(start);

    while let Some((distance, room_position, position, dir)) = queue.pop_front() {
        let (rx, ry) = room_position;

        if distance > 0 {
            let exit = if ry == -1 {
                Some(Direction::Down)
            } else if ry == map.h {
                Some(Direction::Up)
            } else if rx == -1 {
                Some(Direction::Right)
            } else if rx == map.w {
                Some(Direction::Left)
            } else {
                None
            };

            if let Some(next_direction) = exit {
                result.push(Path {
                    distance,
                    direction: next_direction,
                    position,
                });
                continue;
            }
        } else if !map.inside(rx, ry) {
            continue;
        }

        let current = &rooms[&map.at(rx, ry)];
        let available = current.exits(dir);

        let local_position = (position.0 % width, position.1 % height);

        if let Some(options) = available.get(&local_position) {
            for option in options {
                let nx = rx * width + option.position.0;
                let ny = ry * height + option.position.1;

                if !visited.insert((nx, ny)) {
                    continue;
                }

                let (dx, dy) = match option.direction {
                    Direction::Left => (1, 0),
                    Direction::Right => (-1, 0),
                    Direction::Up => (0, 1),
                    Direction::Down => (0, -1),
                };

                queue.push_back((
                    distance + option.distance,
                    (rx + dx, ry + dy),
                    (nx, ny),
                    option.direction,
                ));
            }
        }
    }

    result
}

fn expand_room(room: &Room, rooms: &FxHashMap<u8, Room>, width: i64, height: i64) -> Room {
    let mut left = FxHashMap::default();
    let mut right = FxHashMap::default();
    let mut top = FxHashMap::default();
    let mut bottom = FxHashMap::default();

    for x in 0..room.layout.w {
        let top_room = &rooms[&room.layout.at(x, 0)];

        for entry in top_room.top.keys() {
            let start = (x * width + entry.0, entry.1);

            let paths = recursive_paths(
                (x, 0),
                start,
                Direction::Up,
                &room.layout,
                rooms,
                width,
                height,
            );

            if !paths.is_empty() {
                top.insert(start, paths);
            }
        }

        let bottom_y = room.layout.h - 1;
        let bottom_room = &rooms[&room.layout.at(x, bottom_y)];

        for entry in bottom_room.bottom.keys() {
            let start = (x * width + entry.0, bottom_y * height + entry.1);

            let paths = recursive_paths(
                (x, bottom_y),
                start,
                Direction::Down,
                &room.layout,
                rooms,
                width,
                height,
            );

            if !paths.is_empty() {
                bottom.insert(start, paths);
            }
        }
    }

    for y in 0..room.layout.h {
        let left_room = &rooms[&room.layout.at(0, y)];

        for entry in left_room.left.keys() {
            let start = (entry.0, y * height + entry.1);

            let paths = recursive_paths(
                (0, y),
                start,
                Direction::Left,
                &room.layout,
                rooms,
                width,
                height,
            );

            if !paths.is_empty() {
                left.insert(start, paths);
            }
        }

        let right_x = room.layout.w - 1;
        let right_room = &rooms[&room.layout.at(right_x, y)];

        for entry in right_room.right.keys() {
            let start = (right_x * width + entry.0, y * height + entry.1);

            let paths = recursive_paths(
                (right_x, y),
                start,
                Direction::Right,
                &room.layout,
                rooms,
                width,
                height,
            );

            if !paths.is_empty() {
                right.insert(start, paths);
            }
        }
    }

    Room {
        id: room.id,
        layout: room.layout.clone(),
        pattern: room.pattern.clone(),
        left,
        right,
        top,
        bottom,
    }
}

struct State {
    distance: u64,
    room: (i64, i64),
    position: (i64, i64),
    direction: Direction,
}

impl PartialEq for State {
    fn eq(&self, other: &Self) -> bool {
        self.distance == other.distance
    }
}

impl Eq for State {}

impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        other.distance.cmp(&self.distance)
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn shortest_path(
    start_room: (i64, i64),
    start: (i64, i64),
    map: &Map,
    rooms: &FxHashMap<u8, Room>,
    width: i64,
    height: i64,
) -> Option<u64> {
    let mut heap = BinaryHeap::new();
    let mut distances = FxHashMap::default();

    heap.push(State {
        distance: 0,
        room: start_room,
        position: start,
        direction: Direction::Left,
    });

    distances.insert(start, 0u64);

    while let Some(state) = heap.pop() {
        let (rx, ry) = state.room;

        if rx == map.w {
            return Some(state.distance - 1);
        }

        if !map.inside(rx, ry) {
            continue;
        }

        let current = &rooms[&map.at(rx, ry)];
        let exits = current.exits(state.direction);

        if let Some(options) = exits.get(&(state.position.0 % width, state.position.1 % height)) {
            for option in options {
                let (dx, dy) = match option.direction {
                    Direction::Left => (1, 0),
                    Direction::Right => (-1, 0),
                    Direction::Up => (0, 1),
                    Direction::Down => (0, -1),
                };

                let next_room = (rx + dx, ry + dy);

                let next_position = (
                    rx * width + option.position.0,
                    ry * height + option.position.1,
                );

                let new_distance = state.distance + option.distance;

                if new_distance < *distances.get(&next_position).unwrap_or(&u64::MAX) {
                    distances.insert(next_position, new_distance);

                    heap.push(State {
                        distance: new_distance,
                        room: next_room,
                        position: next_position,
                        direction: option.direction,
                    });
                }
            }
        }
    }

    None
}

fn main() {
    let input = fs::read_to_string("2026/day-12/input.txt").unwrap();

    let mut rooms = FxHashMap::default();

    for block in input.split("\n\n\n") {
        let mut parts = block.split("\n\n");

        let id = parts.next().unwrap().as_bytes()[6];
        let layout = Map::new(parts.next().unwrap());
        let pattern = Map::new(parts.next().unwrap());

        let mut left = FxHashMap::default();
        let mut right = FxHashMap::default();
        let mut top = FxHashMap::default();
        let mut bottom = FxHashMap::default();

        for x in 0..pattern.w {
            for (y, direction) in [(0, Direction::Up), (pattern.h - 1, Direction::Down)] {
                if pattern.at(x, y) == b'.' {
                    let start = (x, y);
                    let paths = find_paths(start, &pattern);

                    if !paths.is_empty() {
                        match direction {
                            Direction::Up => {
                                top.insert(start, paths);
                            }
                            _ => {
                                bottom.insert(start, paths);
                            }
                        }
                    }
                }
            }
        }

        for y in 0..pattern.h {
            for (x, direction) in [(0, Direction::Left), (pattern.w - 1, Direction::Right)] {
                if pattern.at(x, y) == b'.' {
                    let start = (x, y);
                    let paths = find_paths(start, &pattern);

                    if !paths.is_empty() {
                        match direction {
                            Direction::Left => {
                                left.insert(start, paths);
                            }
                            _ => {
                                right.insert(start, paths);
                            }
                        }
                    }
                }
            }
        }

        rooms.insert(
            id,
            Room {
                id,
                layout,
                pattern,
                left,
                right,
                top,
                bottom,
            },
        );
    }

    let base = rooms[&b'T'].layout.clone();

    let mut width = base.w;
    let mut height = base.h;

    for _ in 0..8 {
        let mut expanded = FxHashMap::default();

        for room in rooms.values() {
            expanded.insert(room.id, expand_room(room, &rooms, width, height));
        }

        rooms = expanded;

        width *= base.w;
        height *= base.h;
    }

    let mut answer = u64::MAX;

    for y in 0..base.h {
        let room = &rooms[&base.at(0, y)];

        for entry in room.left.keys() {
            let start = (0, y * height + entry.1);

            if let Some(distance) = shortest_path((0, y), start, &base, &rooms, width, height) {
                answer = answer.min(distance);
            }
        }
    }

    println!("{answer}");
}
