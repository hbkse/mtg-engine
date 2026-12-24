use crate::ids::CRIMSON_WISPS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Crimson Wisps: Target creature becomes red and gains haste until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CRIMSON_WISPS, "Crimson Wisps", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            // Rule 613.1e: a color-changing effect replaces its old colors.
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_colors: Some(vec![Color::Red]),
                    ..Default::default()
                }),
            ),
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            Effect::draw(1),
        ]),
    )
}
