use crate::ids::ENRAGED_CERATOK;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Enraged Ceratok: This creature can't be blocked by creatures with power 2 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENRAGED_CERATOK,
        "Enraged Ceratok",
        "{2}{G}{G}",
        &["Rhino"],
        4,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
    }))
}
