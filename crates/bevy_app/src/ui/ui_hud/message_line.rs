use bevy::prelude::*;
use game_core::game::errors::MoveError;
use game_core::game::player::Player;
use crate::gameplay::game_flow::{GameStateRes, MoveRefused};
use crate::shared::constants::{UI_OUTLINE, UI_PANEL};
use crate::shared::display::LOGICAL_SIZE;

const MESSAGE_SIZE: Vec2 = Vec2::new(560.0, 56.0);
const MESSAGE_TOP: f32 = 522.0;

const DEFAULT_MESSAGE: &str = "Place a piece, or move one of yours";
const REFUSED_COLOR: Color = Color::srgb_u8(0xB5, 0x38, 0x2B);
const REFUSED_SECONDS: f32 = 2.5;

#[derive(Component)]
pub(super) struct MessageLineBox;

#[derive(Component, Default)]
pub(super) struct HudMessage {
    refusal: Option<Refusal>,
}

struct Refusal {
    timer: Timer,
    turn: Player,
}

pub(super) fn spawn_message_line(hud: &mut ChildSpawnerCommands, font: Handle<Font>) {
    let left = (LOGICAL_SIZE.x - MESSAGE_SIZE.x) / 2.0;

    hud.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(left),
            top: Val::Px(MESSAGE_TOP),
            width: Val::Px(MESSAGE_SIZE.x),
            height: Val::Px(MESSAGE_SIZE.y),
            border: UiRect::all(Val::Px(4.0)),
            border_radius: BorderRadius::all(Val::Px(18.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(UI_PANEL),
        BorderColor::all(UI_OUTLINE),
        MessageLineBox,
    ))
    .with_children(|line| {
        line.spawn((
            Text::new(DEFAULT_MESSAGE),
            TextFont { font, font_size: 20.0, ..default() },
            TextColor(UI_OUTLINE),
            HudMessage::default(),
        ));
    });
}

pub(super) fn show_refusals(mut refused: MessageReader<MoveRefused>, game: Res<GameStateRes>, line: Single<(&mut Text, &mut TextColor, &mut HudMessage)>) {
    let Some(refusal) = refused.read().last() else {
        return;
    };
    let turn = game.state.current_player;
    let Some(reason) = refusal_text(refusal.reason, turn) else {
        return;
    };

    let (mut text, mut color, mut message) = line.into_inner();
    text.0 = reason;
    color.0 = REFUSED_COLOR;
    message.refusal = Some(Refusal {
        timer: Timer::from_seconds(REFUSED_SECONDS, TimerMode::Once),
        turn,
    });
}

pub(super) fn reset_message(time: Res<Time>, game: Res<GameStateRes>, line: Single<(&mut Text, &mut TextColor, &mut HudMessage)>) {
    let (mut text, mut color, mut message) = line.into_inner();
    let Some(refusal) = message.refusal.as_mut() else {
        return;
    };

    refusal.timer.tick(time.delta());
    if refusal.timer.is_finished() || refusal.turn != game.state.current_player {
        text.0 = DEFAULT_MESSAGE.to_string();
        color.0 = UI_OUTLINE;
        message.refusal = None;
    }
}

fn refusal_text(reason: MoveError, turn: Player) -> Option<String> {
    match reason {
        MoveError::SameSquare | MoveError::OutOfBounds => None,
        MoveError::NotYourPiece => Some(format!("It's {turn:?}'s turn")),
        other => Some(other.to_string()),
    }
}