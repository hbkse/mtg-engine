use crate::helpers::*;
use crate::ids::NERIV_HEART_OF_THE_STORM;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Neriv, Heart of the Storm: Flying
// If a creature you control that entered this turn would deal damage, it deals twice that much damage instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NERIV_HEART_OF_THE_STORM,
        "Neriv, Heart of the Storm",
        "{1}{R}{W}{B}",
        &["Spirit", "Dragon"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            to: None,
            source: creatures_you_control().entered_zone_this_turn(),
            opponents_only: false,
            to_player: None,
            combat: None,
        },
        instead: Instead::Double,
    }))
}
