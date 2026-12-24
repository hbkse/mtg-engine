use crate::ids::AZUSA_LOST_BUT_SEEKING;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Azusa, Lost but Seeking: You may play two additional lands on each of your turns.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AZUSA_LOST_BUT_SEEKING,
        "Azusa, Lost but Seeking",
        "{2}{G}",
        &["Human", "Monk"],
        1,
        2,
    )
    .legendary()
    // Rule 305.2: each instance is one additional land play.
    .with_ability(Ability::Static(StaticAbility::AdditionalLand))
    .with_ability(Ability::Static(StaticAbility::AdditionalLand))
}
