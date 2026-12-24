use crate::ids::MAGUS_OF_THE_MOAT;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Magus of the Moat: Creatures without flying can't attack.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGUS_OF_THE_MOAT,
        "Magus of the Moat",
        "{2}{W}{W}",
        &["Human", "Wizard"],
        0,
        3,
    )
    // Rule 508.1c: every player's creatures without flying.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::creature().without_keyword(Keyword::Flying),
        restriction: Restriction::CantAttack,
    }))
}
