use crate::ids::ELUSIVE_KRASIS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Elusive Krasis: Evolve
// This creature can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELUSIVE_KRASIS,
        "Elusive Krasis",
        "{1}{G}{U}",
        &["Fish", "Mutant"],
        0,
        4,
    )
    .with_ability(Ability::evolve())
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
}
