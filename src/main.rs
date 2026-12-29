#![allow(dead_code, unused_imports)]

mod block;
mod chunk;
mod mesh;

use block::Block;
use chunk::Chunk;

use bevy::prelude::*;

use bevy::dev_tools::fps_overlay::{FpsOverlayConfig, FpsOverlayPlugin, FrameTimeGraphConfig};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()))
        .add_plugins(FpsOverlayPlugin {
            config: FpsOverlayConfig {
                text_color: Color::WHITE,
                text_config: TextFont::from_font_size(18.0),
                frame_time_graph_config: FrameTimeGraphConfig {
                    enabled: false,
                    ..default()
                },
                ..default()
            },
        })
        .add_systems(Update, (handle_cursor, rotate_camera, move_camera).chain())
        .add_systems(Startup, setup)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
) {
    let mut chunk = Chunk::new();
    chunk.set_block(5, 10, 3, Block::Stone);
    println!("{:?}", chunk.get_block(5, 10, 3));
    println!("{:?}", chunk.get_block(0, 0, 0));

    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: 80.0_f32.to_radians(),
            ..default()
        }),
        Transform::from_xyz(3.0, 3.0, 3.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    let block = meshes.add(Cuboid::new(1.0, 1.0, 1.0));

    let dirt = materials.add(StandardMaterial {
        base_color_texture: Some(asset_server.load("textures/blocks/dirt.png")),
        ..default()
    });

    for x in -10..=10 {
        for z in -10..=10 {
            commands.spawn((
                Mesh3d(block.clone()),
                MeshMaterial3d(dirt.clone()),
                Transform::from_xyz(x as f32, -1.0, z as f32),
            ));
        }
    }

    commands.spawn((
        Mesh3d(meshes.add(mesh::create_cube())),
        MeshMaterial3d(dirt.clone()),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));

    commands.spawn((PointLight::default(), Transform::from_xyz(4.0, 8.0, 2.0)));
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
