use bevy::pbr::AtmosphereSettings;
use bevy::prelude::*;

use crate::ui::Quality;

#[derive(Default, Resource)]
pub(super) struct GraphicsProfile {
    applied: Option<Quality>,
}

pub(super) fn toggle_graphics_profile(
    keys: Res<ButtonInput<KeyCode>>,
    mut game: ResMut<crate::Game>,
    mut profile: ResMut<GraphicsProfile>,
    mut sun: Query<&mut DirectionalLight, With<crate::SunLight>>,
    cameras: Query<
        (Entity, Option<&AtmosphereSettings>),
        (With<crate::FollowCamera>, Without<crate::SunLight>),
    >,
    mut commands: Commands,
) {
    if keys.just_pressed(KeyCode::F2) {
        game.settings.quality = game.settings.quality.toggled();
        let lang = game.settings.language;
        game.notice = if game.settings.quality.shadows_enabled() {
            crate::i18n::t(lang, crate::i18n::Message::NoticeGraphicsQuality).to_string()
        } else {
            crate::i18n::t(lang, crate::i18n::Message::NoticeGraphicsPerformance).to_string()
        };
        game.notice_timer = 3.0;
        if game.persist_settings().is_err() {
            game.notice = crate::i18n::t(lang, crate::i18n::Message::NoticeSaveFailed).to_string();
            game.notice_timer = 3.0;
        }
    }

    let quality = game.settings.quality;
    if profile.applied == Some(quality) {
        return;
    }
    let quality_enabled = quality.shadows_enabled();
    for mut light in &mut sun {
        light.shadow_maps_enabled = quality_enabled;
    }
    for (camera, atmosphere) in &cameras {
        if quality.atmosphere_enabled() && atmosphere.is_none() {
            commands
                .entity(camera)
                .insert(AtmosphereSettings::default());
        } else if !quality.atmosphere_enabled() && atmosphere.is_some() {
            commands.entity(camera).remove::<AtmosphereSettings>();
        }
    }
    profile.applied = Some(quality);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn quality_profile_toggles_between_two_modes() {
        assert_eq!(Quality::Quality.toggled(), Quality::Performance);
        assert_eq!(Quality::Performance.toggled(), Quality::Quality);
    }

    #[test]
    fn f2_switches_shadow_and_atmosphere_settings_in_both_directions() {
        let settings_path = std::env::temp_dir().join(format!(
            "neon_frontier_graphics_settings_test_{}.txt",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&settings_path);
        for initial in [Quality::Quality, Quality::Performance] {
            let mut world = World::new();
            let mut keys = ButtonInput::<KeyCode>::default();
            keys.press(KeyCode::F2);
            world.insert_resource(keys);
            world.insert_resource(GraphicsProfile {
                applied: Some(initial),
            });

            let mut game = crate::Game {
                settings_path: settings_path.clone(),
                ..Default::default()
            };
            game.settings.quality = initial;
            game.bloom = true;
            world.insert_resource(game);

            let sun = world
                .spawn((
                    crate::SunLight,
                    DirectionalLight {
                        shadow_maps_enabled: initial.shadows_enabled(),
                        ..default()
                    },
                ))
                .id();
            let camera = world.spawn(crate::FollowCamera).id();
            if initial.atmosphere_enabled() {
                world
                    .entity_mut(camera)
                    .insert(AtmosphereSettings::default());
            }

            world
                .run_system_once(toggle_graphics_profile)
                .expect("F2 applies the selected graphics profile");
            world.flush();

            let expected = initial.toggled();
            assert_eq!(world.resource::<crate::Game>().settings.quality, expected);
            assert_eq!(
                world
                    .get::<DirectionalLight>(sun)
                    .unwrap()
                    .shadow_maps_enabled,
                expected.shadows_enabled()
            );
            assert_eq!(
                world.get::<AtmosphereSettings>(camera).is_some(),
                expected.atmosphere_enabled()
            );
            assert_eq!(world.resource::<crate::Game>().notice_timer, 3.0);
            assert_eq!(
                crate::save::load_settings_at(&settings_path),
                Some(world.resource::<crate::Game>().settings)
            );
        }
        let _ = std::fs::remove_file(settings_path);
    }

    #[test]
    fn unchanged_quality_does_not_touch_the_scene() {
        let mut world = World::new();
        world.insert_resource(ButtonInput::<KeyCode>::default());
        world.insert_resource(GraphicsProfile {
            applied: Some(Quality::Quality),
        });
        let mut game = crate::Game::default();
        game.settings.quality = Quality::Quality;
        world.insert_resource(game);
        let sun = world
            .spawn((
                crate::SunLight,
                DirectionalLight {
                    shadow_maps_enabled: true,
                    ..default()
                },
            ))
            .id();
        world
            .run_system_once(toggle_graphics_profile)
            .expect("stable profile keeps the scene untouched");
        world.flush();
        assert!(
            world
                .get::<DirectionalLight>(sun)
                .unwrap()
                .shadow_maps_enabled
        );
    }
}
