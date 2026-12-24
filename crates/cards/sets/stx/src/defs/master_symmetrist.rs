use crate::helpers::*;
use crate::ids::MASTER_SYMMETRIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Master Symmetrist: Reach
// Whenever a creature you control with power equal to its toughness attacks, it gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MASTER_SYMMETRIST, "Master Symmetrist", "{2}{G}{G}", &["Rhino", "Druid"], 4, 4)
        .with_keywords(&[Keyword::Reach])
        .with_ability(
            Ability::triggered(
                Trigger::attacks(creatures_you_control().power_equals_toughness(true)),
                vec![],
                Effect::gain_keyword(Objects::Triggering, Keyword::Trample),
            )
            .with_text("Whenever a creature you control with power equal to its toughness attacks, it gains trample until end of turn."),
        )
}
