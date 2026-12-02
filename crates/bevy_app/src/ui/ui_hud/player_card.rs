use bevy::prelude::*;
use game_core::game::game_state::GameState;
use game_core::game::player::Player;
use crate::gameplay::game_flow::GameStateRes;
use crate::shared::constants::{UI_CREAM, UI_MUTED, UI_OUTLINE, UI_PANEL};
use crate::shared::game_settings::{GameMode, GameSettings};

const CARD_IDLE: Color = Color::srgb_u8(0xE9, 0xDD, 0xC2);
const AVATAR_WHITE: Color = Color::srgb_u8(0xF4, 0xE9, 0xC8);
const AVATAR_BLACK: Color = Color::srgb_u8(0x7A, 0x3E, 0x16);

const CARD_SIZE: Vec2 = Vec2::new(250.0, 72.0);
const CARD_SIDE_MARGIN: f32 = 72.0;
const CARD_TOP: f32 = 18.0;
const CARD_RADIUS: f32 = 20.0;
const CARD_SHADOW: f32 = 6.0;
const AVATAR_SIZE: f32 = 34.0;

#[derive(Component)]
pub(super) struct PlayerCard(Player);

#[derive(Component)]
pub(super) struct CardLip(Player);

#[derive(Component)]
pub(super) struct CardStatus(Player);

pub(super) fn spawn_player_card(hud: &mut ChildSpawnerCommands, font: Handle<Font>, settings: &GameSettings, player: Player) {
    let (left, right) = match player {
        Player::White => (Val::Px(CARD_SIDE_MARGIN), Val::Auto),
        Player::Black => (Val::Auto, Val::Px(CARD_SIDE_MARGIN)),
    };

    // Slot
    hud.spawn(Node {
        position_type: PositionType::Absolute,
        left,
        right,
        top: Val::Px(CARD_TOP),
        width: Val::Px(CARD_SIZE.x),
        height: Val::Px(CARD_SIZE.y),
        ..default()
    })
        .with_children(|slot| {
            // Lip
            slot.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(CARD_SHADOW),
                    width: Val::Px(CARD_SIZE.x),
                    height: Val::Px(CARD_SIZE.y),
                    border_radius: BorderRadius::all(Val::Px(CARD_RADIUS)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                CardLip(player),
            ));

            slot.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    padding: UiRect::horizontal(Val::Px(14.0)),
                    border: UiRect::all(Val::Px(4.0)),
                    border_radius: BorderRadius::all(Val::Px(CARD_RADIUS)),
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    ..default()
                },
                BackgroundColor(CARD_IDLE),
                BorderColor::all(UI_OUTLINE),
                PlayerCard(player),
            ))
                .with_children(|card| {
                    spawn_avatar(card, player);
                    spawn_texts(card, font.clone(), settings, player);
                    spawn_clock(card, font, settings);
                });
        });
}


fn spawn_avatar(card: &mut ChildSpawnerCommands, player: Player) {
    let color = match player {
        Player::White => AVATAR_WHITE,
        Player::Black => AVATAR_BLACK,
    };

    card.spawn((
        Node {
            width: Val::Px(AVATAR_SIZE),
            height: Val::Px(AVATAR_SIZE),
            flex_shrink: 0.0,
            padding: UiRect::all(Val::Px(3.0)),
            border_radius: BorderRadius::all(Val::Percent(50.0)),
            ..default()
        },
        BackgroundColor(UI_OUTLINE),
    ))
        .with_children(|ring| {
            ring.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    border_radius: BorderRadius::all(Val::Percent(50.0)),
                    ..default()
                },
                BackgroundColor(color),
            ));
        });
}


fn spawn_texts(card: &mut ChildSpawnerCommands, font: Handle<Font>, settings: &GameSettings, player: Player) {
    card.spawn(Node {
        flex_grow: 1.0,
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(3.0),
        ..default()
    })
        .with_children(|texts| {
            texts.spawn((
                Text::new(player_name(settings, player)),
                TextFont { font: font.clone(), font_size: 20.0, ..default() },
                TextColor(UI_OUTLINE),
            ));
            texts.spawn((
                Text::new(""), // filled by update_cards on the first frame
                TextFont { font, font_size: 16.0, ..default() },
                TextColor(UI_MUTED),
                CardStatus(player),
            ));
        });
}

fn spawn_clock(card: &mut ChildSpawnerCommands, font: Handle<Font>, settings: &GameSettings) {
    let (display, text) = match settings.timer_seconds() {
        Some(seconds) => (Display::Flex, format!("{}:{:02}", seconds / 60, seconds % 60)),
        None => (Display::None, String::new()),
    };

    card.spawn((
        Node {
            display,
            padding: UiRect::axes(Val::Px(10.0), Val::Px(3.0)),
            border: UiRect::all(Val::Px(3.0)),
            border_radius: BorderRadius::all(Val::Px(12.0)),
            ..default()
        },
        BackgroundColor(UI_CREAM),
        BorderColor::all(UI_OUTLINE),
    ))
        .with_children(|clock| {
            clock.spawn((
                Text::new(text),
                TextFont { font, font_size: 22.0, ..default() },
                TextColor(UI_OUTLINE),
            ));
        });
}

fn player_name(settings: &GameSettings, player: Player) -> &'static str {
    match settings.mode {
        GameMode::TwoPlayers => match player {
            Player::White => "White",
            Player::Black => "Black",
        },
        GameMode::VsAi => {
            let human = if settings.human_plays_black { Player::Black } else { Player::White };
            if player == human { "You" } else { "Computer" }
        }
    }
}

fn card_status(state: &GameState, player: Player) -> &'static str {
    match state.winner {
        Some(winner) if winner == player => "Winner",
        Some(_) => "Defeated",
        None if state.current_player == player => "Your turn",
        None => "Waiting",
    }
}

pub(super) fn update_cards(game: Res<GameStateRes>, mut cards: Query<(&PlayerCard, &mut BackgroundColor)>,
    mut lips: Query<(&CardLip, &mut BackgroundColor), Without<PlayerCard>>, mut statuses: Query<(&CardStatus, &mut Text)>, ) {
    let state = &game.state;
    let highlighted = state.winner.unwrap_or(state.current_player);
    
    for (card, mut background) in &mut cards {
        let active = card.0 == highlighted;
        background.set_if_neq(BackgroundColor(if active { UI_PANEL } else { CARD_IDLE }));
    }
    for (lip, mut background) in &mut lips {
        let active = lip.0 == highlighted;
        background.set_if_neq(BackgroundColor(if active { UI_OUTLINE } else { Color::NONE }));
    }
    for (status, mut text) in &mut statuses {
        let wanted = card_status(state, status.0);
        // Compare first: writing the text every frame would make Bevy lay it out again.
        if text.0 != wanted {
            text.0 = wanted.to_string();
        }
    }
}