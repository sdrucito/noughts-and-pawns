use bevy::prelude::*;

pub struct UIButtonPlugin;

impl Plugin for UIButtonPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_message::<ButtonClicked>()
            .add_systems(Update, detect_clicks);
    }
}


#[derive(Message)]
pub struct ButtonClicked(pub Entity);

#[derive(Component, Default)]
pub struct ClickState {
    armed: bool,
}

fn detect_clicks(mut buttons: Query<(Entity, &Interaction, &mut ClickState), Changed<Interaction>>,
    touches: Res<Touches>, mut clicked: MessageWriter<ButtonClicked>) {
    for (entity, interaction, mut state) in &mut buttons {
        match interaction {
            Interaction::Pressed => state.armed = true,
            Interaction::Hovered => {
                if state.armed {
                    clicked.write(ButtonClicked(entity));
                }
                state.armed = false;
            }
            Interaction::None => {
                if state.armed && touches.any_just_released() {
                    clicked.write(ButtonClicked(entity));
                }
                state.armed = false;
            }
        }
    }
}