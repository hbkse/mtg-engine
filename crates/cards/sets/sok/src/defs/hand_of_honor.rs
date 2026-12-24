use crate::ids::HAND_OF_HONOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Hand of Honor: Protection from black
// Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    let from_black =
        || Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(Color::Black));
    CardDefinition::creature(
        HAND_OF_HONOR,
        "Hand of Honor",
        "{W}{W}",
        &["Human", "Samurai"],
        2,
        2,
    )
    .with_ability(Ability::bushido(1))
    .with_ability(from_black())
}
