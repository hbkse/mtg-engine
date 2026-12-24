use crate::ids::CERULEAN_WISPS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Cerulean Wisps: Target creature becomes blue until end of turn. Untap that creature.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CERULEAN_WISPS, "Cerulean Wisps", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            // Rule 613.1e: a color-changing effect replaces its old colors.
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_colors: Some(vec![Color::Blue]),
                    ..Default::default()
                }),
            ),
            Effect::Untap(Objects::Target(0)),
            Effect::draw(1),
        ]),
    )
}
