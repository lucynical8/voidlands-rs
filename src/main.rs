#![allow(dead_code)]

mod atlas;
mod block;
mod bmesh;
mod chunk;
mod terra;
mod world;

use block::Block;
use chunk::Chunk;

use world::VoxelWorld;

use bevy::prelude::*;

use bevy::dev_tools::fps_overlay::{FpsOverlayConfig, FpsOverlayPlugin};

fn main() {
    App::new()
        .init_resource::<VoxelWorld>()
        .insert_resource(ClearColor(Color::srgb(0.45, 0.65, 0.85)))
        .add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()))
        .add_plugins(FpsOverlayPlugin {
            config: FpsOverlayConfig::default(),
        })
        .add_systems(Update, (handle_cursor, rotate_camera, move_camera).chain())
        .add_systems(Startup, setup)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut world: ResMut<VoxelWorld>,
) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(8.0, 7.0, 8.0),
        Projection::Perspective(PerspectiveProjection {
            fov: 1.345,
            ..default()
        }),
    ));

    let atlas = images.add(atlas::create_atlas());

    let block_material = materials.add(StandardMaterial {
        base_color_texture: Some(atlas),
        ..default()
    });

    let mut chunk = Chunk::new();

    for y in 0..16 {
        for z in 0..16 {
            for x in 0..16 {
                let dx = x as i32 - 8;
                let dy = y as i32 - 7;
                let dz = z as i32 - 8;

                let cavern = dx * dx + dy * dy + dz * dz <= 53;
                let front_tunnel = dz < 0 && dx * dx + dy * dy <= 6;
                let side_tunnel = dx > 0 && (dy + 2).pow(2) + (dz - 2).pow(2) <= 5;
                let skylight = dy > 0 && (dx - 2).pow(2) + (dz + 2).pow(2) <= 9;
                let pit = dy < 0 && dx * dx + dz * dz <= 12;

                let bridge = dy == -3 && dx.abs() <= 1;
                let column = (dx + 4).pow(2) + (dz + 2).pow(2) <= 2 + dy * dy / 4;

                if (cavern || front_tunnel || side_tunnel || skylight || pit) && !bridge && !column
                {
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

    let mesh = bmesh::create_chunk_mesh(&chunk);

    world.insert_chunk(IVec3::ZERO, chunk);

    commands.spawn((
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(block_material),
        Transform::default(),
    ));

    commands.spawn((
        DirectionalLight {
            illuminance: 10000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(4.0, 8.0, 2.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::window::{CursorGrabMode, CursorOptions};

fn handle_cursor(
    mut cursor: Single<&mut CursorOptions>,
    mouse: Res<ButtonInput<MouseButton>>,
    keyboard: Res<ButtonInput<KeyCode>>,
) {
    if mouse.just_pressed(MouseButton::Left) {
        cursor.grab_mode = CursorGrabMode::Locked;
        cursor.visible = false;
    }

    if keyboard.just_pressed(KeyCode::Escape) {
        cursor.grab_mode = CursorGrabMode::None;
        cursor.visible = true;
    }
}

fn rotate_camera(
    mut transform: Single<&mut Transform, With<Camera3d>>,
    mouse: Res<AccumulatedMouseMotion>,
    cursor: Single<&CursorOptions>,
) {
    if cursor.grab_mode != CursorGrabMode::Locked {
        return;
    }

    let delta = mouse.delta;
    if delta == Vec2::ZERO {
        return;
    }

    let (yaw, pitch, _) = transform.rotation.to_euler(EulerRot::YXZ);

    let yaw = yaw - delta.x * 0.0035;
    let pitch = pitch - delta.y * 0.0035;
    let pitch = pitch.clamp(-1.55, 1.55);

    transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0);
}

fn move_camera(
    mut transform: Single<&mut Transform, With<Camera3d>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
) {
    let mut direction = Vec3::ZERO;

    let mut forward = *transform.forward();
    forward.y = 0.0;
    let forward = forward.normalize_or_zero();

    let mut right = *transform.right();
    right.y = 0.0;
    let right = right.normalize_or_zero();

    if keyboard.pressed(KeyCode::KeyW) {
        direction += forward;
    }
    if keyboard.pressed(KeyCode::KeyS) {
        direction -= forward;
    }
    if keyboard.pressed(KeyCode::KeyA) {
        direction -= right;
    }
    if keyboard.pressed(KeyCode::KeyD) {
        direction += right;
    }
    if keyboard.pressed(KeyCode::Space) {
        direction += Vec3::Y;
    }
    if keyboard.pressed(KeyCode::ShiftLeft) {
        direction -= Vec3::Y;
    }
    if direction == Vec3::ZERO {
        return;
    }

    transform.translation += direction.normalize() * time.delta_secs() * 5.0;
}
