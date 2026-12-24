use crate::helpers::*;
use crate::ids::SPECTRAL_LYNX;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Spectral Lynx: Protection from green
// {B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPECTRAL_LYNX,
        "Spectral Lynx",
        "{1}{W}",
        &["Cat", "Spirit"],
        2,
        1,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Green),
    ))
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{B}: Regenerate this creature."),
    )
}
