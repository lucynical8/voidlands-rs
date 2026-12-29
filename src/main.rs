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
    mut camera: Query<&mut Transform, With<Camera3d>>,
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

    for mut transform in &mut camera {
        let (yaw, pitch, _) = transform.rotation.to_euler(EulerRot::YXZ);

        let yaw = yaw - delta.x * 0.0035;
        let pitch = pitch - delta.y * 0.0035;
        let pitch = pitch.clamp(-1.55, 1.55);

        transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0);
    }
}

fn move_camera(
    mut camera: Query<&mut Transform, With<Camera3d>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
) {
    for mut transform in &mut camera {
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
            continue;
        }

        transform.translation += direction.normalize_or_zero() * time.delta_secs() * 5.0;
    }
}
