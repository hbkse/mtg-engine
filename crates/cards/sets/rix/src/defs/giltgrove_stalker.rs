use crate::ids::GILTGROVE_STALKER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Giltgrove Stalker: This creature can't be blocked by creatures with power 2 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GILTGROVE_STALKER,
        "Giltgrove Stalker",
        "{1}{G}",
        &["Merfolk", "Warrior"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
    }))
}
