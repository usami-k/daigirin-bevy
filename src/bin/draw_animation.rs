use bevy::color::palettes::css::*;
use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, swing)
        .run();
}

#[derive(Component)]
struct SwingAnimation {
    speed: f32,
    amplitude: f32,
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2d);

    commands.spawn((
        Mesh2d(meshes.add(Circle::new(100.))),
        MeshMaterial2d(materials.add(Color::from(SKY_BLUE))),
        Transform::from_xyz(0., 0., 0.),
        SwingAnimation { speed: 2., amplitude: 400. },
    ));
}

fn swing(
    time: Res<Time>,
    mut query: Query<(&SwingAnimation, &mut Transform)>,
) {
    for (animation, mut transform) in &mut query {
        let position = (time.elapsed_secs() * animation.speed).sin();
        transform.translation.x = animation.amplitude * position;
    }
}
