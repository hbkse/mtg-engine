use crate::ids::HAND_OF_CRUELTY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Hand of Cruelty: Protection from white
// Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAND_OF_CRUELTY,
        "Hand of Cruelty",
        "{B}{B}",
        &["Human", "Samurai"],
        2,
        2,
    )
    .with_ability(Ability::bushido(1))
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
    ))
}
