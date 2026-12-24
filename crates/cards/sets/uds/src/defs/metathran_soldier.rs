use crate::ids::METATHRAN_SOLDIER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Metathran Soldier: This creature can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        METATHRAN_SOLDIER,
        "Metathran Soldier",
        "{1}{U}",
        &["Metathran", "Soldier"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
}
