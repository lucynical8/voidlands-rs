use crate::block::Block;
use crate::chunk::Chunk;

pub fn generate_chunk() -> Chunk {
    let mut chunk = Chunk::new();

    for y in 0..16 {
        for z in 0..16 {
            for x in 0..16 {
                let dx = x as i32 - 8;
                let dy = y as i32 - 7;
                let dz = z as i32 - 8;

                let cavern = dx * dx + dy * dy + dz * dz <= 53;

                let tunnel_z = dx * dx + dy * dy <= 6;
                let tunnel_x = (dy + 2).pow(2) + (dz - 2).pow(2) <= 5;

                let skylight = dy > 0 && (dx - 2).pow(2) + (dz + 2).pow(2) <= 9;
                let pit = dy < 0 && dx * dx + dz * dz <= 12;

                let bridge = dy == -3 && dx.abs() <= 1;
                let column = (dx + 4).pow(2) + (dz + 2).pow(2) <= 2 + dy * dy / 4;

                let open = cavern || tunnel_z || tunnel_x || skylight || pit;

                if open && !bridge && !column {
                    continue;
                }

                let block = match y {
                    0..=2 => Block::Stone,
                    3 => Block::Dirt,
                    4 => Block::Grass,
                    _ => Block::Stone,
                };

                chunk.set_block(x, y, z, block);
            }
        }
    }
    chunk
}
