use bevy::input::touch::Touch;
use bevy::input::InputSystems;
use bevy::prelude::*;

const TOUCH_HOLD_OFFSET: Vec2 = Vec2::new(0.0, 64.0);

pub struct PointerPlugin;

impl Plugin for PointerPlugin {
    fn build(&self, app: &mut App) {
        app
            .init_resource::<Pointer>()
            .add_systems(PreUpdate, update_pointer.after(InputSystems));
    }
}

#[derive(Resource, Default)]
pub struct Pointer {
    position: Option<Vec2>,
    just_pressed: bool,
    just_released: bool,
    just_canceled: bool,
    finger: Option<u64>,
}

impl Pointer {
    pub fn position(&self) -> Option<Vec2> {
        self.position
    }

    pub fn just_pressed(&self) -> bool {
        self.just_pressed
    }

    pub fn just_released(&self) -> bool {
        self.just_released
    }

    pub fn just_canceled(&self) -> bool {
        self.just_canceled
    }

    pub fn hold_offset(&self) -> Vec2 {
        if self.finger.is_some() && !self.just_pressed {
            TOUCH_HOLD_OFFSET
        } else {
            Vec2::ZERO
        }
    }
}

fn update_pointer(mut pointer: ResMut<Pointer>, touches: Res<Touches>, mouse: Res<ButtonInput<MouseButton>>, windows: Query<&Window>) {
    let followed = pointer.finger.filter(|id| {
        touches.get_pressed(*id).is_some() || touches.just_released(*id) || touches.just_canceled(*id)
    });
    pointer.finger = followed.or_else(|| touches.iter_just_pressed().map(Touch::id).next());

    if let Some(id) = pointer.finger {
        let touch = touches
            .get_pressed(id)
            .or_else(|| touches.get_released(id))
            .or_else(|| touches.iter_just_canceled().find(|touch| touch.id() == id))
            .or_else(|| touches.iter_just_pressed().find(|touch| touch.id() == id));
        pointer.position = touch.map(Touch::position);
        pointer.just_pressed = touches.just_pressed(id);
        pointer.just_released = touches.just_released(id);
        pointer.just_canceled = touches.just_canceled(id);
        return;
    }

    pointer.position = windows.single().ok().and_then(Window::cursor_position);
    pointer.just_pressed = mouse.just_pressed(MouseButton::Left);
    pointer.just_released = mouse.just_released(MouseButton::Left);
    pointer.just_canceled = false;
}