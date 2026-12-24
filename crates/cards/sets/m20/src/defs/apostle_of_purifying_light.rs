use crate::helpers::*;
use crate::ids::APOSTLE_OF_PURIFYING_LIGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Apostle of Purifying Light: Protection from black (This creature can't be blocked, targeted, dealt damage, enchanted, or equipped by anything black.)
// {2}: Exile target card from a graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        APOSTLE_OF_PURIFYING_LIGHT,
        "Apostle of Purifying Light",
        "{1}{W}",
        &["Human", "Cleric"],
        2,
        1,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("{2}: Exile target card from a graveyard."),
    )
}
