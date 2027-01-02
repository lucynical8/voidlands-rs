#![allow(dead_code)]

mod atlas;
mod block;
mod bmesh;
mod chunk;
mod terra;
mod world;

use world::VoxelWorld;

use terra::TerrainGenerator;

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
        .add_systems(
            Update,
            (handle_cursor, rotate_camera, move_camera, track_chunk).chain(),
        )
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
    commands
        .spawn((
            Camera3d::default(),
            Transform::from_xyz(8.0, 7.0, 8.0),
            Projection::Perspective(PerspectiveProjection {
                fov: 1.345,
                ..default()
            }),
        ))
        .with_child((
            PointLight {
                intensity: 50000.0,
                range: 25.0,
                ..default()
            },
            Transform::default(),
        ));

    let atlas = images.add(atlas::create_atlas());

    let block_material = materials.add(StandardMaterial {
        base_color_texture: Some(atlas),
        ..default()
    });

    let generator = TerrainGenerator::new(12345);

    let chunk_radius: i32 = 1;

    for y in -chunk_radius..=chunk_radius {
        for z in -chunk_radius..=chunk_radius {
            for x in -chunk_radius..=chunk_radius {
                let position = IVec3::new(x, y, z);
                let chunk = generator.generate_chunk(position);
                world.insert_chunk(position, chunk);
            }
        }
    }

    for y in -chunk_radius..=chunk_radius {
        for z in -chunk_radius..=chunk_radius {
            for x in -chunk_radius..=chunk_radius {
                let position = IVec3::new(x, y, z);

                let mesh = bmesh::create_chunk_mesh(&world, position);
                let translation = world::chunk_to_world(position).as_vec3();

                commands.spawn((
                    Mesh3d(meshes.add(mesh)),
                    MeshMaterial3d(block_material.clone()),
                    Transform::from_translation(translation),
                ));
            }
        }
    }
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

fn track_chunk(camera: Single<&Transform, With<Camera3d>>, mut previous: Local<Option<IVec3>>) {
    let block = world::position_to_block(camera.translation);
    let chunk = world::world_to_chunk(block);

    if *previous == Some(chunk) {
        return;
    }

    *previous = Some(chunk);

    println!("current chunk: {:?}", chunk);
}
