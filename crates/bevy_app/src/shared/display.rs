use bevy::camera::ScalingMode;
use bevy::prelude::*;
use bevy::ui::UiScale;

pub const LOGICAL_SIZE: Vec2 = Vec2::new(960.0, 640.0);

pub struct Tier {
    pub folder: &'static str,
    pub size: UVec2,
}

impl Tier {
    pub fn scale(&self) -> f32 {
        (self.size.x as f32 / LOGICAL_SIZE.x).min(self.size.y as f32 / LOGICAL_SIZE.y)
    }
}

pub const TIERS: [Tier; 4] = [
    Tier { folder: "960x640",   size: UVec2::new(960, 640) },
    Tier { folder: "1920x1080", size: UVec2::new(1920, 1080) },
    Tier { folder: "2560x1440", size: UVec2::new(2560, 1440) },
    Tier { folder: "3840x2160", size: UVec2::new(3840, 2160) },
];

const SCALE_EPSILON: f32 = 1e-3;

#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
pub struct DisplayTier(usize);

impl DisplayTier {
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub fn index(self) -> usize {
        self.0
    }

    pub fn tier(self) -> &'static Tier {
        &TIERS[self.0]
    }

    pub fn path(self, relative: &str) -> String {
        format!("{}/{}", self.tier().folder, relative)
    }

    fn unit_scale(self) -> Vec3 {
        Vec3::splat(1.0 / self.tier().scale())
    }

    fn for_scale(scale: f32) -> Self {
        let index = TIERS
            .iter()
            .position(|tier| tier.scale() >= scale - SCALE_EPSILON)
            .unwrap_or(TIERS.len() - 1);
        Self(index)
    }
}


#[derive(Component)]
pub struct TierImage(pub String);

#[derive(Component)]
pub struct CoverBackground;

pub fn tier_sprite(tier: DisplayTier, assets: &AssetServer, path: &str, translation: Vec3) -> (Sprite, Transform, TierImage) {
    (
        Sprite::from_image(assets.load(tier.path(path))),
        Transform::from_translation(translation).with_scale(tier.unit_scale()),
        TierImage(path.to_string()),
    )
}

pub fn tier_image_node(tier: DisplayTier, assets: &AssetServer, path: &str) -> (ImageNode, TierImage) {
    (ImageNode::new(assets.load(tier.path(path))), TierImage(path.to_string()))
}


pub fn spawn_layout_area(commands: &mut Commands, marker: impl Bundle, content: impl FnOnce(&mut ChildSpawnerCommands)) {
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
            marker,
        ))
        .with_children(|layer| {
            layer
                .spawn(Node {
                    width: Val::Px(LOGICAL_SIZE.x),
                    height: Val::Px(LOGICAL_SIZE.y),
                    ..default()
                })
                .with_children(content);
        });
}

pub struct DisplayPlugin;

impl Plugin for DisplayPlugin {
    fn build(&self, app: &mut App) {
        app
            .insert_resource(DisplayTier(0))
            .add_systems(Startup, spawn_camera)
            .add_systems(Update, (update_display, retier_images, cover_background).chain());
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: LOGICAL_SIZE.x,
                min_height: LOGICAL_SIZE.y,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
}
fn fit_scale(size: UVec2) -> f32 {
    (size.x as f32 / LOGICAL_SIZE.x).min(size.y as f32 / LOGICAL_SIZE.y)
}
fn update_display(camera: Query<&Camera, With<Camera2d>>, mut ui_scale: ResMut<UiScale>, mut tier: ResMut<DisplayTier>) {
    let Ok(camera) = camera.single() else {
        return;
    };
    let (Some(size), Some(factor)) = (camera.physical_target_size(), camera.target_scaling_factor()) else {
        return;
    };
    if size.x == 0 || size.y == 0 {
        return;
    }

    let scale = fit_scale(size);

    let wanted_ui_scale = scale / factor;
    if (ui_scale.0 - wanted_ui_scale).abs() > f32::EPSILON {
        ui_scale.0 = wanted_ui_scale;
    }
    tier.set_if_neq(DisplayTier::for_scale(scale));
}

fn retier_images(tier: Res<DisplayTier>, assets: Res<AssetServer>, mut sprites: Query<(&TierImage, &mut Sprite, &mut Transform)>, mut nodes: Query<(&TierImage, &mut ImageNode)>) {
    if !tier.is_changed() {
        return;
    }

    for (image, mut sprite, mut transform) in &mut sprites {
        sprite.image = assets.load(tier.path(&image.0));
        transform.scale = tier.unit_scale();
    }
    for (image, mut node) in &mut nodes {
        node.image = assets.load(tier.path(&image.0));
    }
}

fn cover_background(camera: Query<&Camera, With<Camera2d>>, tier: Res<DisplayTier>, mut backgrounds: Query<&mut Transform, With<CoverBackground>>) {
    let Ok(camera) = camera.single() else {
        return;
    };
    let Some(size) = camera.physical_target_size() else {
        return;
    };
    if size.x == 0 || size.y == 0 {
        return;
    }

    let view = size.as_vec2() / fit_scale(size);
    let image = tier.tier().size.as_vec2() / tier.tier().scale();
    let cover = (view.x / image.x).max(view.y / image.y).max(1.0);

    let wanted = tier.unit_scale() * cover;
    for mut transform in &mut backgrounds {
        if transform.scale != wanted {
            transform.scale = wanted;
        }
    }
}