mod mini_board;

use bevy::prelude::*;
use bevy::text::Justify;
use crate::AppState;
use crate::shared::constants::{UI_CREAM, UI_OUTLINE};
use crate::shared::game_overlay::GameOverlay;
use crate::ui::ui_button::ButtonClicked;
use crate::ui::ui_cartoon_button::{spawn_cartoon_button, CartoonButtonKind};
use crate::ui::ui_overlay::spawn_overlay;
use crate::ui::ui_panel::{spawn_cartoon_panel_with, PANEL_WIDE};
use mini_board::{spawn_mini_board, Diagram};

const TITLE_FONT_SIZE: f32 = 38.0;
const CARD_WIDTH: f32 = 160.0;
const CARD_GAP: f32 = 14.0;
const CARD_COUNT: f32 = 4.0;
const CARD_BORDER: f32 = 3.0;
const CARD_RADIUS: f32 = 18.0;
const CARD_PADDING: f32 = 12.0;
const CARD_TEXT_COLOR: Color = Color::srgb_u8(0x4A, 0x33, 0x20);
const BUTTON_SIZE: Vec2 = Vec2::new(180.0, 56.0);

// Both ways to get here show the same panel; they differ in where "Got it" goes back to.
const RULES_OVERLAYS: [GameOverlay; 2] = [
    GameOverlay::Rules { from_menu: false },
    GameOverlay::Rules { from_menu: true },
];

pub struct RulesPlugin;

impl Plugin for RulesPlugin {
    fn build(&self, app: &mut App) {
        for overlay in RULES_OVERLAYS {
            app.add_systems(OnEnter(overlay), show_rules);
        }
        app.add_systems(Update, close_rules.run_if(in_state(AppState::InGame)));
    }
}

/// The "Got it" button of the rules overlay.
#[derive(Component)]
struct RulesCloseButton;

struct RuleCard {
    title: &'static str,
    text: &'static str,
    diagram: Diagram,
}

const CARDS: [RuleCard; 4] = [
    RuleCard {
        title: "Place or move",
        text: "Place a piece from your reserve on an empty cell, or move one of yours.",
        diagram: [
            ".o..",
            ".Woo",
            ".o..",
            "....",
        ],
    },
    RuleCard {
        title: "Capture",
        text: "A captured piece goes back to its owner's reserve.",
        diagram: [
            "....",
            "WoX.",
            "....",
            "....",
        ],
    },
    RuleCard {
        title: "Pawns",
        text: "White pawns go up, black pawns go down. At the edge, a pawn turns around.",
        diagram: [
            ".v..",
            ".^..",
            ".^..",
            ".W..",
        ],
    },
    RuleCard {
        title: "Win",
        text: "Line up all 4 of your pieces in a row, column or diagonal.",
        diagram: [
            "*...",
            ".*..",
            "..*.",
            "...*",
        ],
    },
];

fn show_rules(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font = asset_server.load("fonts/Fredoka-Bold.ttf");
    spawn_rules_overlay(&mut commands, font, RulesCloseButton);
}

pub fn spawn_rules_overlay<T: Component>(commands: &mut Commands, font: Handle<Font>, close_button: T) {
    spawn_overlay(commands, |overlay| {
        spawn_rules_panel(overlay, font, close_button);
    });
}

fn spawn_rules_panel<T: Component>(parent: &mut ChildSpawnerCommands, font: Handle<Font>, close_button: T) {
    let cards_width = CARD_COUNT * CARD_WIDTH + (CARD_COUNT - 1.0) * CARD_GAP;

    spawn_cartoon_panel_with(parent, cards_width, PANEL_WIDE, |panel| {
        panel.spawn((
            Text::new("How to play"),
            TextFont { font: font.clone(), font_size: TITLE_FONT_SIZE, ..default() },
            TextColor(UI_OUTLINE),
        ));

        panel
            .spawn(Node {
                column_gap: Val::Px(CARD_GAP),
                ..default()
            })
            .with_children(|row| {
                for card in CARDS {
                    spawn_card(row, font.clone(), card);
                }
            });

        panel.spawn((
            Text::new("Pieces move as in chess."),
            TextFont { font: font.clone(), font_size: 18.0, ..default() },
            TextColor(UI_OUTLINE),
        ));

        spawn_cartoon_button(panel, font, "Got it", close_button,
            CartoonButtonKind::Primary, BUTTON_SIZE, 28.0);
    });
}

// Dark outer node with the fill inside, not a border: see `spawn_button_frame`.
fn spawn_card(row: &mut ChildSpawnerCommands, font: Handle<Font>, card: RuleCard) {
    row.spawn((
        Node {
            width: Val::Px(CARD_WIDTH),
            flex_shrink: 0.0,
            padding: UiRect::all(Val::Px(CARD_BORDER)),
            border_radius: BorderRadius::all(Val::Px(CARD_RADIUS)),
            ..default()
        },
        BackgroundColor(UI_OUTLINE),
    ))
    .with_children(|outer| {
        outer
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(8.0),
                    padding: UiRect::all(Val::Px(CARD_PADDING)),
                    border_radius: BorderRadius::all(Val::Px(CARD_RADIUS - CARD_BORDER)),
                    ..default()
                },
                BackgroundColor(UI_CREAM),
            ))
            .with_children(|inner| {
                spawn_mini_board(inner, card.diagram);

                inner.spawn((
                    Text::new(card.title),
                    TextFont { font: font.clone(), font_size: 20.0, ..default() },
                    TextColor(UI_OUTLINE),
                ));
                inner.spawn((
                    Text::new(card.text),
                    TextFont { font, font_size: 16.0, ..default() },
                    TextColor(CARD_TEXT_COLOR),
                    TextLayout::new_with_justify(Justify::Center),
                    // Full width: the lines wrap at the card, not at the longest line
                    Node { width: Val::Percent(100.0), ..default() },
                ));
            });
    });
}

fn close_rules(
    mut clicks: MessageReader<ButtonClicked>,
    close_buttons: Query<(), With<RulesCloseButton>>,
    overlay: Res<State<GameOverlay>>,
    mut next_overlay: ResMut<NextState<GameOverlay>>,
) {
    for click in clicks.read() {
        if close_buttons.contains(click.0) {
            next_overlay.set(overlay.get().back());
        }
    }
}