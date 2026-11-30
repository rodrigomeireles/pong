use std::{f32::consts::PI, ops::Add};

use bevy::{
    color::palettes::css::*, math::{FloatPow, NormedVectorSpace}, prelude::*, ui_widgets::{Activate, ActivateOnPress, Button}, window::PrimaryWindow,
};
use rand::seq::IndexedRandom;

#[derive(States, Default, Debug, Clone, Hash, Eq, PartialEq)]
enum PlayState {
    #[default]
    Playing,
    Paused,
}

#[derive(States, Default, Debug, Clone, Hash, Eq, PartialEq)]
enum P2 {
    #[default]
    Player,
    CPU,
}


fn main() {
    let plugins = DefaultPlugins;
    #[cfg(target_arch = "wasm32")]
    let plugins = plugins.set(WindowPlugin {
        primary_window: Some(Window {
            canvas: Some("#pong".into()),
            resolution: (1280, 720).into(),
            fit_canvas_to_parent: false,
            resizable: false,
            ..default()
        }),
        ..default()
    });
    App::new()
        .add_plugins(plugins)
        .init_resource::<Score>()
        .init_resource::<SoundEffect>()
        .init_state::<PlayState>()
        .init_state::<P2>()
        .add_systems(Startup, setup)
        .add_systems(OnEnter(PlayState::Paused), open_pause_menu)
        .add_systems(
            Update,
            (
                escape_pause_toggle,
                update_score_label,
                ((control_system), ( paddle_collision_system, velocity_system, cpu_system.run_if(in_state(P2::CPU))).chain(), collision_system)
                    .run_if(match_in_progress)
                    .run_if(in_state(PlayState::Playing)),
            ),
        )
        .run();
}

#[derive(Resource, Default)]
struct Score {
    p1: i32,
    p2: i32,
}

#[derive(Component)]
struct Velocity {
    x: f32,
    y: f32,
}

fn random_ball_velocity(speed: f32) -> Velocity {
    let mut angle = rand::random::<f32>() * std::f32::consts::PI;
    if angle <= PI / 2.0 {
        angle -= PI / 4.0
    } else {
        angle += PI / 4.0
    }
    Velocity {
        x: speed * angle.cos(),
        y: speed * angle.sin(),
    }
}

#[derive(Component)]
struct Collidable;

#[derive(Component)]
struct ScoreLabel;

#[derive(Component)]
struct Ball;

#[derive(Component, PartialEq)]
enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    window: Single<&Window, With<PrimaryWindow>>,
    asset_server: Res<AssetServer>,
) {
    commands.spawn(Camera2d);
    commands.spawn((
        PlaybackSettings::LOOP,
        AudioPlayer::new(
            asset_server.load("883080__benson_arizona__20261121_1208_colinton_churchyard.mp3"),
        ),
    ));
    let circle = Mesh2d(meshes.add(Circle::new(10.0)));
    let paddle = Mesh2d(meshes.add(Rectangle::new(20.0, 100.0)));
    let (w, h) = (window.width(), window.height());
    let thickness = 8.0;
    let horizontal = Mesh2d(meshes.add(Rectangle::new(w, thickness)));
    let vertical = Mesh2d(meshes.add(Rectangle::new(thickness, h - 2.0 * thickness)));
    let x = (w - thickness) / 2.0;
    let y = (h - thickness) / 2.0;

    let white = MeshMaterial2d(materials.add(ColorMaterial::from_color(WHITE)));
    let green = MeshMaterial2d(materials.add(ColorMaterial::from_color(GREEN)));
    let red = MeshMaterial2d(materials.add(ColorMaterial::from_color(DARK_RED)));

    commands.spawn_batch([
        (
            paddle.clone(),
            green.clone(),
            Transform::from_xyz(-600.0, 0.0, 0.0),
            Collidable,
            Side::Left,
            Velocity { x: 0.0, y: 0.0 },
        ),
        (
            paddle,
            green,
            Transform::from_xyz(600.0, 0.0, 0.0),
            Collidable,
            Side::Right,
            Velocity { x: 0.0, y: 0.0 },
        ),
    ]);

    commands.spawn_batch([
        (
            horizontal.clone(),
            red.clone(),
            Transform::from_xyz(0.0, y, 0.0),
            Collidable,
            Side::Top,
        ),
        (
            horizontal,
            red.clone(),
            Transform::from_xyz(0.0, -y, 0.0),
            Collidable,
            Side::Bottom,
        ),
        (
            vertical.clone(),
            red.clone(),
            Transform::from_xyz(-x, 0.0, 0.0),
            Collidable,
            Side::Left,
        ),
        (
            vertical,
            red,
            Transform::from_xyz(x, 0.0, 0.0),
            Collidable,
            Side::Right,
        ),
    ]);
    commands.spawn((
        circle,
        white,
        Transform::default(),
        Collidable,
        random_ball_velocity(50.0_f32.hypot(300.0)),
        Ball,
    ));

    commands.spawn((
        ScoreLabel,
        Text2d::new("0 : 0"),
        TextLayout::justify(Justify::Center),
        Transform::from_xyz(0.0, window.height() / 2.0 - 50.0, 1.0),
    ));
}

fn velocity_system(time: Res<Time>, mut query: Query<(&mut Transform, &Velocity)>) {
    for (mut transform, velocity) in &mut query {
        let displacement = Vec3::new(velocity.x, velocity.y, 0.0) * time.delta_secs();
        transform.translation += displacement;
    }
}

fn paddle_collision_system(
    time: Res<Time>,
    mut ball: Single<(&Transform, &mut Velocity), With<Ball>>,
    paddles: Query<(&Transform, &Velocity, &Side), Without<Ball>>,
    mut commands: Commands,
    sfx: Res<SoundEffect>,
) {
    // paddle is w 20 h 100
    // ball is r 10
    let w = 20.0;
    let h = 100.0;
    let (ball_pos, ball_vel) = &mut *ball;
    let dt = time.delta_secs();
    let next_ball = ball_pos.translation.truncate() + Vec2::new(ball_vel.x, ball_vel.y) * dt;
    for (t, vel, _) in &paddles {
        let next_paddle = t.translation.truncate() + Vec2::new(vel.x, vel.y) * dt;
        let dist = next_ball - next_paddle;
        let dx = dist.x.clamp(-w / 2.0, w / 2.0);
        let dy = dist.y.clamp(-h / 2.0, h / 2.0);
        let x = dist.x - dx;
        let y = dist.y - dy;
        if x.squared().add(y.squared()).le(&100.0) {
            // we're colliding!!!
            if (ball_pos.translation.y - 10.0 > t.translation.y + h/2.0) | (ball_pos.translation.y + 10.0 < t.translation.y - h/2.0) {
                // top down collision
                ball_vel.y *= -1.0;
                choose_sfx(SFX::Paddle, &mut commands, &sfx);
                break;
            }
            ball_vel.x *= -1.0;
            ball_vel.y += vel.y;
            choose_sfx(SFX::Paddle, &mut commands, &sfx);
            break;
        }
    }
}

fn collision_system(
    mut ball: Single<(&mut Transform, &mut Velocity), With<Ball>>,
    surfaces: Query<(&Transform, &Side), Without<Velocity>>,
    mut score: ResMut<Score>,
    mut commands: Commands,
    sfx: Res<SoundEffect>,
) {
    let (ball_pos, ball_vel) = &mut *ball;
    let thickness = 8.0 / 2.0;
    for (t, s) in &surfaces {
        match s {
            Side::Left | Side::Right => {
                let x = ball_pos.translation.x;
                match s {
                    Side::Left if x <= t.translation.x + thickness => score.p2 += 1,
                    Side::Right if x >= t.translation.x - thickness => score.p1 += 1,
                    _ => continue,
                }
                println!("P1: {} | P2: {}", score.p1, score.p2);
                ball_pos.translation = Vec3::ZERO;
                let speed = 360.0;
                **ball_vel = random_ball_velocity(speed);
                break;
            }
            Side::Top => {
                let max_y = t.translation.y - thickness - 10.0;
                if ball_pos.translation.y >= max_y {
                    ball_pos.translation.y = max_y;
                    ball_vel.y = -ball_vel.y.abs();
                    choose_sfx(SFX::Rail, &mut commands, &sfx);
                }
            }
            Side::Bottom => {
                let min_y = t.translation.y + thickness + 10.0;
                if ball_pos.translation.y <= min_y {
                    ball_pos.translation.y = min_y;
                    ball_vel.y = ball_vel.y.abs();
                    choose_sfx(SFX::Rail, &mut commands, &sfx);
                }
            }
        }
    }
}

const PADDLE_SPEED: f32 = 300.0;

fn control_system(
    keys: Res<ButtonInput<KeyCode>>,
    p2: Res<State<P2>>,
    mut paddles: Query<(&Transform, &mut Velocity, &Side), Without<Ball>>,
) {
    for (_, mut vel, side) in &mut paddles {
        if *p2.get() == P2::CPU && *side == Side::Right { continue };
        let (up, down) = match side {
            Side::Left => (KeyCode::KeyW, KeyCode::KeyS),
            Side::Right => (KeyCode::ArrowUp, KeyCode::ArrowDown),
            _ => continue,
        };

        vel.y = match (keys.pressed(up), keys.pressed(down)) {
            (true, false) => PADDLE_SPEED,
            (false, true) => -PADDLE_SPEED,
            _ => 0.0,
        };
    }
}

fn cpu_system(
    ball: Single<(&Transform, &Velocity), With<Ball>>,
mut paddles: Query<(&Transform, &mut Velocity, &Side), Without<Ball>>) {
    for (t, mut vel, side) in &mut paddles {
        if *side != Side::Right {continue};
        let dir = ball.0.translation.y - t.translation.y;
        vel.y = (dir/(dir.norm()+f32::EPSILON)) * PADDLE_SPEED; // in case it zeroes
        break;
    }
}

fn match_in_progress(scores: Res<Score>) -> bool {
    if scores.p1 == 10 || scores.p2 == 10 {
        return false;
    }
    true
}

fn update_score_label(p2: Res<State<P2>>, scores: Res<Score>, mut label: Single<&mut Text2d, With<ScoreLabel>>) {
    if !scores.is_changed() {
        return;
    }

    let score_line = format!("{} : {}", scores.p1, scores.p2);

    label.0 = if scores.p1 >= 10 {
        format!("{score_line}\nPlayer 1 wins!")
    } else if scores.p2 >= 10 {
        let s = match p2.get() {
            P2::Player => "Player 2",
            P2::CPU => "CPU",
        };
        format!("{score_line}\n{s} wins!")
    } else {
        score_line
    };
}

// SFX
#[derive(Resource)]
struct SoundEffect {
    paddle: [Handle<AudioSource>; 15],
    rail: [Handle<AudioSource>; 29],
}

// We can setup the logic for how to load our assets in the `FromWorld` trait.
// This code is called via `init_resource`.
impl FromWorld for SoundEffect {
    fn from_world(world: &mut World) -> Self {
        let asset_server = world.resource::<AssetServer>();
        let load = |n: usize| asset_server.load::<AudioSource>(format!("pong - Marker {n}.wav"));
        let mut rail_ids = (2..=45).filter(|n| n % 3 != 0);
        SoundEffect {
            paddle: std::array::from_fn(|i| load(3 * (i + 1))),
            rail: std::array::from_fn(|_| load(rail_ids.next().unwrap())),
        }
    }
}

enum SFX {
    Paddle,
    Rail,
}

fn choose_sfx(sfx_type: SFX, commands: &mut Commands, sfx: &SoundEffect) {
    let handler = match sfx_type {
        SFX::Paddle => sfx.paddle.as_slice(),
        SFX::Rail => sfx.rail.as_slice(),
    };

    if let Some(clip) = handler.choose(&mut rand::rng()) {
        commands.spawn((AudioPlayer::new(clip.clone()), PlaybackSettings::DESPAWN));
    }
}

// UI
fn menu_button(caption: &'static str) -> impl Bundle {
    (
        Button,
        ActivateOnPress,
        Node {
            width: px(180),
            height: px(48),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgb(0.2, 0.25, 0.35)),
        children![Text::new(caption)],
    )
}

fn resume(_: On<Activate>, mut next: ResMut<NextState<PlayState>>) {
    next.set(PlayState::Playing);
}

fn restart(
    _: On<Activate>,
    mut score: ResMut<Score>,
    mut movers: Query<(&mut Transform, &mut Velocity, Has<Ball>)>,
    mut next: ResMut<NextState<PlayState>>,
    mut next_p2: ResMut<NextState<P2>>,
) {
    *score = Score::default();

    for (mut transform, mut velocity, is_ball) in &mut movers {
        if is_ball {
            transform.translation = Vec3::ZERO;
            *velocity = random_ball_velocity(50.0_f32.hypot(300.0));
        } else {
            transform.translation.y = 0.0;
            *velocity = Velocity { x: 0.0, y: 0.0 };
        }
    }
    next_p2.set(P2::Player);
    next.set(PlayState::Playing);
}

fn open_pause_menu(mut commands: Commands) {
    commands
        .spawn((
            DespawnOnExit(PlayState::Paused),
            Node {
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: px(12),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.7)),
        ))
        .with_children(|menu| {
            menu.spawn(Text::new("Paused"));
            menu.spawn(menu_button("Resume")).observe(resume);
            menu.spawn(menu_button("Player vs Player")).observe(restart);
            menu.spawn(menu_button("Player vs CPU")).observe(restart_cpu);
        });
}

fn escape_pause_toggle(
    keys: Res<ButtonInput<KeyCode>>,
    current: Res<State<PlayState>>,
    mut next: ResMut<NextState<PlayState>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        let next_state = match current.get() {
            PlayState::Playing => PlayState::Paused,
            PlayState::Paused => PlayState::Playing,
        };
        next.set(next_state);
    }
}

fn restart_cpu(
    _: On<Activate>,
    mut score: ResMut<Score>,
    mut movers: Query<(&mut Transform, &mut Velocity, Has<Ball>)>,
    mut next: ResMut<NextState<PlayState>>,
    mut next_p2: ResMut<NextState<P2>>,
) {
    *score = Score::default();

    for (mut transform, mut velocity, is_ball) in &mut movers {
        if is_ball {
            transform.translation = Vec3::ZERO;
            *velocity = random_ball_velocity(50.0_f32.hypot(300.0));
        } else {
            transform.translation.y = 0.0;
            *velocity = Velocity { x: 0.0, y: 0.0 };
        }
    }
    next_p2.set(P2::CPU);
    next.set(PlayState::Playing);
}
