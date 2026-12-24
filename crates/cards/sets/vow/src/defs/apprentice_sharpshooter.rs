use crate::ids::APPRENTICE_SHARPSHOOTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Apprentice Sharpshooter: Reach
// Training (Whenever this creature attacks with another creature with greater power, put a +1/+1 counter on this creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        APPRENTICE_SHARPSHOOTER,
        "Apprentice Sharpshooter",
        "{2}{G}",
        &["Human", "Archer"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(Ability::training())
}
