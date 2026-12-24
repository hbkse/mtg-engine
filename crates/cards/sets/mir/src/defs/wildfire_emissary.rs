use crate::helpers::*;
use crate::ids::WILDFIRE_EMISSARY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Wildfire Emissary: Protection from white
// {1}{R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILDFIRE_EMISSARY,
        "Wildfire Emissary",
        "{3}{R}",
        &["Efreet"],
        2,
        4,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
    ))
    .with_ability(
        Ability::activated(vec![mana("{1}{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{1}{R}: This creature gets +1/+0 until end of turn."),
    )
}
