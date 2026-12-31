use bevy::prelude::*;

pub fn world_to_chunk(position: IVec3) -> IVec3 {
    position.div_euclid(IVec3::splat(16))
}

pub fn world_to_local(position: IVec3) -> IVec3 {
    position.rem_euclid(IVec3::splat(16))
}

pub fn chunk_to_world(position: IVec3) -> IVec3 {
    position * 16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positive_coordinates() {
        let position = IVec3::new(35, 18, 7);

        assert_eq!(world_to_chunk(position), IVec3::new(2, 1, 0));
        assert_eq!(world_to_local(position), IVec3::new(3, 2, 7));
    }

    #[test]
    fn negative_coordinates() {
        let position = IVec3::new(-1, -16, -17);

        assert_eq!(world_to_chunk(position), IVec3::new(-1, -1, -2));
        assert_eq!(world_to_local(position), IVec3::new(15, 0, 15));
    }

    #[test]
    fn coordinate_roundtrip() {
        let position = IVec3::new(123, -456, 789);

        let chunk = world_to_chunk(position);
        let local = world_to_local(position);

        assert_eq!(chunk_to_world(chunk) + local, position);
    }
}
