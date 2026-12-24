use crate::helpers::*;
use crate::ids::NEXUS_WARDENS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Nexus Wardens: Reach
// Constellation — Whenever an enchantment you control enters, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEXUS_WARDENS,
        "Nexus Wardens",
        "{2}{G}",
        &["Satyr", "Archer"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(constellation(), vec![], Effect::gain_life(2)).with_text(
            "Constellation — Whenever an enchantment you control enters, you gain 2 life.",
        ),
    )
}
