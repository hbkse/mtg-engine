use crate::ids::FLEET_FOOTED_MONK;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Fleet-Footed Monk: This creature can't be blocked by creatures with power 2 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLEET_FOOTED_MONK,
        "Fleet-Footed Monk",
        "{1}{W}",
        &["Human", "Monk"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().min_power(2)),
    }))
}
