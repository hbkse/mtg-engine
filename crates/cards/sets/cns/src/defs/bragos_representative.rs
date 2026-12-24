use crate::ids::BRAGOS_REPRESENTATIVE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Brago's Representative: While voting, you get an additional vote. (The votes can be for different choices or for the same choice.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRAGOS_REPRESENTATIVE,
        "Brago's Representative",
        "{2}{W}",
        &["Human", "Advisor"],
        1,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::additional_vote()))
}
