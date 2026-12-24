use crate::ids::PETRIFIED_WOOD_KIN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Petrified Wood-Kin: This spell can't be countered.
// Bloodthirst X (This creature enters with X +1/+1 counters on it, where X is the damage dealt to your opponents this turn.)
// Protection from instants
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PETRIFIED_WOOD_KIN,
        "Petrified Wood-Kin",
        "{6}{G}",
        &["Elemental", "Warrior"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_ability(Ability::bloodthirst_x())
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Instant),
    ))
}
