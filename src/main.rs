use rand::Rng;
use core::panic;
use std::{collections::HashMap, fmt::Error, io};
use colored::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Coords {
    pub x: u32,
    pub y: u32,
    pub z: u32,
}

impl Coords {
    pub fn new(x: u32, y: u32, z: u32) -> Self {
        Coords { x, y, z }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Material {
    Air,
    Granite,
    Water,
    Soil,
}

impl Material {
    pub fn to_char(&self) -> char {
        match self {
            Material::Air => '.',
            Material::Soil => '#',
            Material::Granite => 'G',
            Material::Water => '~',
        }
    }

    pub fn to_colored_char(&self) -> ColoredString {
        match self {
            Material::Air => self.to_char().to_string().white(),
            Material::Soil => self.to_char().to_string().yellow(),
            Material::Granite => self.to_char().to_string().truecolor(105, 105, 105), // Dark Gray
            Material::Water => self.to_char().to_string().blue(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tile {
    pub material: Material,
    // Add other props (is_mined, light_level, ...)
}

pub struct World {
    width: u32,
    height: u32,
    depth: u32,
    tiles: Vec<Tile>,
}

pub struct DepthLayer {
    pub weights: HashMap<Material, u32>,
}

impl DepthLayer {
    pub fn new() -> Self {
        DepthLayer {
            weights: HashMap::new(),
        }
    }

    pub fn with_weight(mut self, material: Material, weight: u32) -> Self {
        self.weights.insert(material, weight);
        self
    }
}

fn select_material_by_weight<R: Rng>(layer: &DepthLayer, rng: &mut R) -> Material {
    let total_weight: u32 = layer.weights.values().sum();
    let mut random_point = rng.random_range(0..total_weight);

    for (material, weight) in layer.weights.iter() {
        if random_point < *weight {
            return *material;
        }
        random_point -= weight;
    }

    *layer.weights.keys().next().unwrap_or(&Material::Air)
}

impl World {
    fn get_index(&self, coords: &Coords) -> usize {
        (coords.z * self.width * self.height + coords.y * self.width + coords.x) as usize
    }

    fn check_coords(&self, coords: &Coords) -> bool {
        if coords.x >= self.width || coords.y >= self.height || coords.z >= self.depth {
            return false;
        }
        true
    }

    pub fn get_tile(&self, coords: &Coords) -> Option<&Tile> {
        if !self.check_coords(coords) {
            return None;
        }

        let index = self.get_index(coords);

        self.tiles.get(index)
    }

    pub fn get_tile_mut(&mut self, coords: &Coords) -> Option<&mut Tile> {
        if !self.check_coords(coords) {
            return None;
        }

        let index = self.get_index(coords);

        self.tiles.get_mut(index)
    }

    pub fn new(width: u32, height: u32, depth: u32) -> Result<Self, String> {
        if width > WORLD_WIDTH {
            return Err(String::from("Invalid width"));
        }
        if height > WORLD_HEIGHT {
            return Err(String::from("Invalid height"));
        }
        if depth > WORLD_DEPTH {
            return Err(String::from("Invalid depth"));
        }

        let mut rng = rand::rng();

        let mut world = World {
            width,
            height,
            depth,
            tiles: Vec::new(),
        };

        let air_layer_z = depth - 1;
        let soil_layer_z = depth - 5;
        let bedrock_layer_z = depth - 20;

        let air_layer = DepthLayer::new().with_weight(Material::Air, 100);
        let soil_layer = DepthLayer::new()
            .with_weight(Material::Air, 10)
            .with_weight(Material::Soil, 70)
            .with_weight(Material::Granite, 20);
        let bedrock_layer = DepthLayer::new()
            .with_weight(Material::Air, 10)
            .with_weight(Material::Granite, 70)
            .with_weight(Material::Soil, 20);
        for level in 0..width {
            let layer = match level {
                level if level <= bedrock_layer_z => &bedrock_layer,
                level if level <= soil_layer_z => &soil_layer,
                _ => &air_layer,
            };

            for y in 0..height {
                for x in 0..width {
                    let selected_material = select_material_by_weight(layer, &mut rng);

                    let tile = Tile {
                        material: selected_material,
                    };
                    world.tiles.push(tile);
                }
            }
        }
        Ok(world)
    }

    pub fn print_z_level(&self, level: u32) -> Result<(), String> {
        if level >= self.depth {
            return Err(String::from(format!(
                "Error: z-level {} out of bounds (max: {})",
                level, self.depth
            )));
        }
        for y in 0..self.height {
            for x in 0..self.width {
                let coords = Coords { x, y, z: level };
                if let Some(tile) = self.get_tile(&coords) {
                    print!("{}", tile.material.to_colored_char());
                } else {
                    panic!("Tile not found {} {} {}", x, y, level);
                }
            }
            println!();
        }
        Ok(())
    }
}

pub const WORLD_WIDTH: u32 = 256;
pub const WORLD_HEIGHT: u32 = 256;
pub const WORLD_DEPTH: u32 = 100;

fn main() {
    let world = World::new(80, 80, 30).unwrap();

    let mut exit = false;
    let stdin = io::stdin();
    let mut buf = String::from("");
    while !exit {
        buf.clear();
        match stdin.read_line(&mut buf) {
            Ok(_) => {
                let cmd = buf.chars().nth(0).unwrap_or('_');
                match cmd {
                    'l' => {
                        let leng = buf.len();
                        let arg= &buf[1..leng-1].to_string();
                        let level = arg.parse::<u32>();
                        match level {
                            Ok(parsed_level) => {
                                if let Err(e) = world.print_z_level(parsed_level) {
                                    println!("{}", e);
                                }
                            },
                            Err(e) => { println!("Error parsing level command!");}
                        }
                    },
                    'e' => { 
                        exit = true;
                    }
                    _ => continue,
                }
            },
            Err(e) => panic!("Error while reading io: {}", e),
        }
    }
}
