use crate::ids::PARHELION_PATROL;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Parhelion Patrol: Flying
// Vigilance
// Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with lesser power.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PARHELION_PATROL,
        "Parhelion Patrol",
        "{3}{W}",
        &["Human", "Knight"],
        2,
        3,
    )
    .with_keywords(&[Flying, Vigilance])
    .with_ability(Ability::mentor())
}
