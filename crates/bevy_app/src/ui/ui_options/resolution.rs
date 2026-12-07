use bevy::ecs::system::If;
use bevy::prelude::*;
use bevy::ui::{FocusPolicy, GlobalZIndex};
use bevy::window::{Monitor, MonitorSelection, PrimaryMonitor, WindowMode, WindowPosition};
use crate::shared::constants::{UI_CREAM, UI_MUTED, UI_OUTLINE};
use crate::shared::display::{DisplayTier, TIERS};
use crate::ui::ui_button::ButtonClicked;
use crate::ui::ui_cartoon_button::{spawn_arrow_button, spawn_cartoon_button, CartoonButtonKind};
use crate::ui::ui_overlay::OverlayRoot;
use crate::ui::ui_panel::{spawn_cartoon_panel_with, PANEL_COMPACT};
use super::{show_options_in_menu, OptionsBody};

const CONFIRM_SECONDS: f32 = 15.0;
const DIALOG_WIDTH: f32 = 320.0;
const BUTTON_SIZE: Vec2 = Vec2::new(256.0, 56.0);
const BUTTON_FONT_SIZE: f32 = 24.0;
const DIALOG_GAP: f32 = 16.0;
const DIALOG_BUTTON_SIZE: Vec2 = Vec2::new((DIALOG_WIDTH - DIALOG_GAP) / 2.0, 56.0);
const DIALOG_Z: i32 = 30;
const LEAVE_FULLSCREEN_FRAMES: u8 = 3;
type Monitors<'w, 's> = Query<'w, 's, (&'static Monitor, Has<PrimaryMonitor>)>;

#[derive(Clone, Copy)]
struct DisplaySetting {
    fullscreen: bool,
    size: UVec2,
}

impl DisplaySetting {
    fn of(window: &Window) -> Self {
        Self {
            fullscreen: window.mode != WindowMode::Windowed,
            size: window.resolution.physical_size(),
        }
    }

    fn same_as(self, other: Self) -> bool {
        self.fullscreen == other.fullscreen && (self.fullscreen || self.size == other.size)
    }
}

#[derive(Resource, Clone)]
struct DisplayChoice {
    fullscreen: bool,
    tiers: Vec<usize>,
    selected: usize,
}

impl DisplayChoice {
    fn setting(&self) -> DisplaySetting {
        DisplaySetting { fullscreen: self.fullscreen, size: TIERS[self.tiers[self.selected]].size }
    }

    fn label(&self) -> String {
        let size = TIERS[self.tiers[self.selected]].size;
        format!("{} x {}", size.x, size.y)
    }

    fn follow(&mut self, setting: DisplaySetting) {
        self.fullscreen = setting.fullscreen;
        if let Some(position) = self.tiers.iter().position(|&tier| TIERS[tier].size == setting.size) {
            self.selected = position;
        }
    }
}

#[derive(Resource)]
pub struct PendingResolution {
    previous: DisplaySetting,
    timer: Timer,
}


#[derive(Resource)]
struct WindowTarget {
    setting: DisplaySetting,
    wait: u8,
}

#[derive(Component)]
struct ModeArrow;

#[derive(Component)]
enum ResolutionArrow {
    Previous,
    Next,
}

#[derive(Component)]
struct ApplyButton;

#[derive(Component)]
struct ModeLabel;

#[derive(Component)]
struct ResolutionLabel;

#[derive(Component)]
struct ResolutionGroup;

#[derive(Component)]
struct ResolutionDialog;

#[derive(Component)]
struct Countdown;

#[derive(Component)]
enum DialogButton {
    Keep,
    Revert,
}

pub fn build(app: &mut App) {
    app
        .add_systems(Update, fill_options_body.after(show_options_in_menu))
        .add_systems(Update, (display_arrows, apply_button, apply_window_target, hide_panel_while_asking))
        .add_systems(Update, show_choice.run_if(resource_exists_and_changed::<DisplayChoice>))
        .add_systems(Update, (countdown, dialog_buttons, dialog_escape));
}

pub fn no_resolution_dialog(pending: Option<Res<PendingResolution>>) -> bool {
    pending.is_none()
}

fn find_monitor<'a>(window: &Window, monitors: &'a Monitors) -> Option<&'a Monitor> {
    if let WindowPosition::At(position) = window.position {
        let center = position + window.resolution.physical_size().as_ivec2() / 2;
        let under_center = monitors.iter().map(|(monitor, _)| monitor).find(|monitor| {
            let min = monitor.physical_position;
            let max = min + monitor.physical_size().as_ivec2();
            center.cmpge(min).all() && center.cmplt(max).all()
        });
        if under_center.is_some() {
            return under_center;
        }
    }
    monitors.iter().find(|(_, primary)| *primary).or_else(|| monitors.iter().next()).map(|(monitor, _)| monitor)
}

fn centered_position(monitor: &Monitor, size: UVec2) -> IVec2 {
    let free = (monitor.physical_size().as_ivec2() - size.as_ivec2()).max(IVec2::ZERO);
    monitor.physical_position + free / 2
}

fn initial_choice(window: &Window, tier: DisplayTier) -> DisplayChoice {
    let tiers: Vec<usize> = (0..TIERS.len()).collect();
    let size = window.resolution.physical_size();
    let selected = tiers
        .iter()
        .position(|&candidate| TIERS[candidate].size == size)
        .or_else(|| tiers.iter().position(|&candidate| candidate >= tier.index()))
        .unwrap_or(tiers.len() - 1);
    DisplayChoice { fullscreen: window.mode != WindowMode::Windowed, tiers, selected }
}

struct Selector {
    caption: &'static str,
    text: String,
    display: Display,
}

fn spawn_selector(parent: &mut ChildSpawnerCommands, font: Handle<Font>, selector: Selector, group: impl Bundle, label: impl Bundle, arrows: (impl Component, impl Component)) {
    parent
        .spawn((
            Node {
                display: selector.display,
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                ..default()
            },
            group,
        ))
        .with_children(|group| {
            group.spawn((
                Text::new(selector.caption),
                TextFont { font: font.clone(), font_size: 16.0, ..default() },
                TextColor(UI_MUTED),
            ));

            group
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(64.0),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        padding: UiRect::horizontal(Val::Px(8.0)),
                        border: UiRect::all(Val::Px(4.0)),
                        border_radius: BorderRadius::all(Val::Px(20.0)),
                        ..default()
                    },
                    BackgroundColor(UI_CREAM),
                    BorderColor::all(UI_OUTLINE),
                ))
                .with_children(|row| {
                    spawn_arrow_button(row, font.clone(), "<", arrows.0);
                    row.spawn((
                        Text::new(selector.text),
                        TextFont { font: font.clone(), font_size: 28.0, ..default() },
                        TextColor(UI_OUTLINE),
                        label,
                    ));
                    spawn_arrow_button(row, font, ">", arrows.1);
                });
        });
}

fn mode_text(fullscreen: bool) -> &'static str {
    if fullscreen { "Fullscreen" } else { "Windowed" }
}

fn resolution_display(fullscreen: bool) -> Display {
    if fullscreen { Display::None } else { Display::Flex }
}

fn fill_options_body(
    bodies: Query<Entity, Added<OptionsBody>>,
    windows: Query<&Window>,
    tier: Res<DisplayTier>,
    asset_server: Res<AssetServer>,
    mut commands: Commands,
) {
    let Ok(window) = windows.single() else {
        return;
    };

    for body in &bodies {
        let choice = initial_choice(window, *tier);
        let font: Handle<Font> = asset_server.load("fonts/Fredoka-Bold.ttf");

        commands.entity(body).with_children(|body| {
            spawn_selector(
                body,
                font.clone(),
                Selector { caption: "DISPLAY", text: mode_text(choice.fullscreen).to_string(), display: Display::Flex },
                (),
                ModeLabel,
                (ModeArrow, ModeArrow),
            );
            spawn_selector(
                body,
                font.clone(),
                Selector { caption: "RESOLUTION", text: choice.label(), display: resolution_display(choice.fullscreen) },
                ResolutionGroup,
                ResolutionLabel,
                (ResolutionArrow::Previous, ResolutionArrow::Next),
            );
            spawn_cartoon_button(body, font, "Apply", ApplyButton,
                CartoonButtonKind::Primary, BUTTON_SIZE, BUTTON_FONT_SIZE);
        });
        commands.insert_resource(choice);
    }
}

fn show_choice(choice: Res<DisplayChoice>, mut mode: Query<&mut Text, (With<ModeLabel>, Without<ResolutionLabel>)>,
    mut size: Query<&mut Text, With<ResolutionLabel>>, mut group: Query<&mut Node, With<ResolutionGroup>>) {
    for mut text in &mut mode {
        text.0 = mode_text(choice.fullscreen).to_string();
    }
    for mut text in &mut size {
        text.0 = choice.label();
    }
    for mut node in &mut group {
        node.display = resolution_display(choice.fullscreen);
    }
}

fn display_arrows(mut clicks: MessageReader<ButtonClicked>, mode_arrows: Query<(), With<ModeArrow>>, resolution_arrows: Query<&ResolutionArrow>, choice: Option<ResMut<DisplayChoice>>) {
    let Some(mut choice) = choice else {
        return;
    };

    for click in clicks.read() {
        if mode_arrows.contains(click.0) {
            choice.fullscreen = !choice.fullscreen;
        } else if let Ok(arrow) = resolution_arrows.get(click.0) {
            let count = choice.tiers.len();
            choice.selected = match arrow {
                ResolutionArrow::Next => (choice.selected + 1) % count,
                ResolutionArrow::Previous => (choice.selected + count - 1) % count,
            };
        }
    }
}

fn hide_panel_while_asking(
    pending: Option<Res<PendingResolution>>,
    mut panels: Query<&mut Visibility, With<OverlayRoot>>,
) {
    let wanted = if pending.is_some() { Visibility::Hidden } else { Visibility::Inherited };
    for mut visibility in &mut panels {
        if *visibility != wanted {
            *visibility = wanted;
        }
    }
}

fn apply_window_target(
    target: Option<ResMut<WindowTarget>>,
    mut windows: Query<&mut Window>,
    monitors: Monitors,
    mut commands: Commands,
) {
    let Some(mut target) = target else {
        return;
    };
    if target.wait > 0 {
        target.wait -= 1;
        return;
    }
    let Ok(mut window) = windows.single_mut() else {
        commands.remove_resource::<WindowTarget>();
        return;
    };

    if target.setting.fullscreen {
        window.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Current);
    } else if window.mode != WindowMode::Windowed {
        window.mode = WindowMode::Windowed;
        target.wait = LEAVE_FULLSCREEN_FRAMES;
        return;
    } else {
        let size = target.setting.size;
        window.resolution.set_physical_resolution(size.x, size.y);
        let position = find_monitor(&window, &monitors).map(|monitor| centered_position(monitor, size));
        if let Some(position) = position {
            window.position = WindowPosition::At(position);
        }
    }
    commands.remove_resource::<WindowTarget>();
}

fn apply_button(
    mut clicks: MessageReader<ButtonClicked>,
    apply: Query<(), With<ApplyButton>>,
    choice: Option<Res<DisplayChoice>>,
    pending: Option<Res<PendingResolution>>,
    windows: Query<&Window>,
    asset_server: Res<AssetServer>,
    mut commands: Commands,
) {
    let (Some(choice), None) = (choice, pending) else {
        return;
    };

    for click in clicks.read() {
        if !apply.contains(click.0) {
            continue;
        }
        let Ok(window) = windows.single() else {
            continue;
        };

        let wanted = choice.setting();
        let previous = DisplaySetting::of(window);
        if previous.same_as(wanted) {
            continue;
        }

        commands.insert_resource(WindowTarget { setting: wanted, wait: 0 });
        commands.insert_resource(PendingResolution {
            previous,
            timer: Timer::from_seconds(CONFIRM_SECONDS, TimerMode::Once),
        });
        spawn_dialog(&mut commands, asset_server.load("fonts/Fredoka-Bold.ttf"));
        break;
    }
}

fn spawn_dialog(commands: &mut Commands, font: Handle<Font>) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba_u8(0x2B, 0x1D, 0x12, 128)),
            FocusPolicy::Block,
            GlobalZIndex(DIALOG_Z),
            ResolutionDialog,
        ))
        .with_children(|root| {
            spawn_cartoon_panel_with(root, DIALOG_WIDTH, PANEL_COMPACT, |panel| {
                panel.spawn((
                    Text::new("Keep these settings?"),
                    TextFont { font: font.clone(), font_size: 28.0, ..default() },
                    TextColor(UI_OUTLINE),
                ));
                panel.spawn((
                    Text::new(countdown_text(CONFIRM_SECONDS.ceil() as u32)),
                    TextFont { font: font.clone(), font_size: 20.0, ..default() },
                    TextColor(UI_OUTLINE),
                    Countdown,
                ));

                panel
                    .spawn(Node { column_gap: Val::Px(DIALOG_GAP), ..default() })
                    .with_children(|row| {
                        spawn_cartoon_button(row, font.clone(), "Revert", DialogButton::Revert,
                            CartoonButtonKind::Secondary, DIALOG_BUTTON_SIZE, BUTTON_FONT_SIZE);
                        spawn_cartoon_button(row, font.clone(), "Keep", DialogButton::Keep,
                            CartoonButtonKind::Primary, DIALOG_BUTTON_SIZE, BUTTON_FONT_SIZE);
                    });
            });
        });
}

fn countdown_text(seconds: u32) -> String {
    format!("Going back in {seconds} s")
}

fn countdown(
    time: Res<Time>,
    mut pending: If<ResMut<PendingResolution>>,
    mut text: Query<&mut Text, With<Countdown>>,
    dialogs: Query<Entity, With<ResolutionDialog>>,
    mut choice: Option<ResMut<DisplayChoice>>,
    mut commands: Commands,
) {
    pending.timer.tick(time.delta());

    if pending.timer.is_finished() {
        revert(&pending, &dialogs, &mut choice, &mut commands);
        return;
    }

    let wanted = countdown_text(pending.timer.remaining_secs().ceil() as u32);
    for mut text in &mut text {
        if text.0 != wanted {
            text.0 = wanted.clone();
        }
    }
}

fn dialog_buttons(
    mut clicks: MessageReader<ButtonClicked>,
    buttons: Query<&DialogButton>,
    pending: If<Res<PendingResolution>>,
    dialogs: Query<Entity, With<ResolutionDialog>>,
    mut choice: Option<ResMut<DisplayChoice>>,
    mut commands: Commands,
) {
    for click in clicks.read() {
        match buttons.get(click.0) {
            Ok(DialogButton::Keep) => {
                close_dialog(&dialogs, &mut commands);
                return;
            }
            Ok(DialogButton::Revert) => {
                revert(&pending, &dialogs, &mut choice, &mut commands);
                return;
            }
            Err(_) => {}
        }
    }
}

fn dialog_escape(
    keys: Res<ButtonInput<KeyCode>>,
    pending: If<Res<PendingResolution>>,
    dialogs: Query<Entity, With<ResolutionDialog>>,
    mut choice: Option<ResMut<DisplayChoice>>,
    mut commands: Commands,
) {
    if keys.just_pressed(KeyCode::Escape) {
        revert(&pending, &dialogs, &mut choice, &mut commands);
    }
}

fn revert(
    pending: &PendingResolution,
    dialogs: &Query<Entity, With<ResolutionDialog>>,
    choice: &mut Option<ResMut<DisplayChoice>>,
    commands: &mut Commands,
) {
    commands.insert_resource(WindowTarget { setting: pending.previous, wait: 0 });
    if let Some(choice) = choice {
        choice.follow(pending.previous);
    }
    close_dialog(dialogs, commands);
}

fn close_dialog(dialogs: &Query<Entity, With<ResolutionDialog>>, commands: &mut Commands) {
    for dialog in dialogs {
        commands.entity(dialog).despawn();
    }
    commands.remove_resource::<PendingResolution>();
}