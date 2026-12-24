use crate::ids::APHOTIC_WISPS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Aphotic Wisps: Target creature becomes black and gains fear until end of turn. (It can't be blocked except by artifact creatures and/or black creatures.)
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(APHOTIC_WISPS, "Aphotic Wisps", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            // Rule 105.3: it becomes black only, replacing its old colors.
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_colors: Some(vec![Color::Black]),
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
            Effect::gain_ability(Objects::Target(0), Ability::Keyword(Keyword::Fear)),
            Effect::draw(1),
        ]),
    )
}
