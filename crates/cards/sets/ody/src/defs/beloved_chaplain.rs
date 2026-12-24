use crate::ids::BELOVED_CHAPLAIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Beloved Chaplain: Protection from creatures
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BELOVED_CHAPLAIN,
        "Beloved Chaplain",
        "{1}{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
    ))
}
