use crate::ids::AERIE_AUXILIARY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;

// Aerie Auxiliary: Flying
// When this creature enters, support 2. (Put a +1/+1 counter on each of up to two other target creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AERIE_AUXILIARY,
        "Aerie Auxiliary",
        "{3}{W}",
        &["Bird", "Soldier"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    // Rule 701.41a.
    .with_ability(Ability::support_on_enter(2))
}
