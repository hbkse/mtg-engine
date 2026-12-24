use crate::ids::SUNHOME_STALWART;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike};
use mtg_engine_core::card::CardDefinition;

// Sunhome Stalwart: First strike (This creature deals combat damage before creatures without first strike.)
// Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with lesser power.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNHOME_STALWART,
        "Sunhome Stalwart",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(Ability::mentor())
}
