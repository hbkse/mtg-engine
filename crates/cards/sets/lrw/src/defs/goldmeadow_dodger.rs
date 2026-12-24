use crate::ids::GOLDMEADOW_DODGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Goldmeadow Dodger: This creature can't be blocked by creatures with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLDMEADOW_DODGER,
        "Goldmeadow Dodger",
        "{W}",
        &["Kithkin", "Rogue"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().min_power(4)),
    }))
}
