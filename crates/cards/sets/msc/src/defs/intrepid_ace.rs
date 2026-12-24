use crate::ids::INTREPID_ACE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Intrepid Ace: This creature gets +2/+0 as long as it isn't attacking or blocking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INTREPID_ACE,
        "Intrepid Ace",
        "{R}",
        &["Human", "Pilot"],
        2,
        1,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::attached_self().with(Predicate::Not(Box::new(Predicate::InCombat))),
        2,
        0,
    ))
}
