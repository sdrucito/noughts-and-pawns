use bevy::platform::time::Instant;
use bevy::prelude::*;

const REFRESH_SECONDS: f32 = 0.5;
const FONT_SIZE: f32 = 24.0;

/// Debug aid: frames per second in the top-left corner.
/// Only active when built with `--features fps_counter`.
pub struct FpsCounterPlugin;

#[derive(Component)]
struct FpsText;

/// Frames counted since the text was last refreshed.
struct FrameWindow {
    start: Instant,
    frames: u32,
}

impl Default for FrameWindow {
    fn default() -> Self {
        Self { start: Instant::now(), frames: 0 }
    }
}

impl Plugin for FpsCounterPlugin {
    fn build(&self, app: &mut App) {
        if !cfg!(feature = "fps_counter") {
            return;
        }
        app.add_systems(Startup, spawn_counter)
            .add_systems(Update, update_counter);
    }
}

fn spawn_counter(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(4.0),
                left: Val::Px(4.0),
                padding: UiRect::all(Val::Px(4.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
            GlobalZIndex(100),
        ))
        .with_children(|root| {
            root.spawn((
                Text::new("... fps"),
                TextFont { font_size: FONT_SIZE, ..default() },
                TextColor(Color::WHITE),
                FpsText,
            ));
        });
}

// Frames divided by wall-clock time, like MangoHud. Bevy's `Time` is not used:
// it takes its instants partly from the render thread, so its deltas jitter.
fn update_counter(mut window: Local<FrameWindow>, mut text: Single<&mut Text, With<FpsText>>) {
    window.frames += 1;
    let seconds = window.start.elapsed().as_secs_f32();
    if seconds < REFRESH_SECONDS {
        return;
    }

    let fps = window.frames as f32 / seconds;
    text.0 = format!("{fps:.0} fps  {:.1} ms", 1000.0 / fps);
    *window = FrameWindow::default();
}