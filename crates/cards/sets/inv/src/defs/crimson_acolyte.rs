use crate::helpers::*;
use crate::ids::CRIMSON_ACOLYTE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Crimson Acolyte: Protection from red
// {W}: Target creature gains protection from red until end of turn.
pub fn card() -> CardDefinition {
    let from_red =
        || Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(Color::Red));
    CardDefinition::creature(
        CRIMSON_ACOLYTE,
        "Crimson Acolyte",
        "{1}{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(from_red())
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![TargetSpec::creature()],
            Effect::gain_ability(Objects::Target(0), from_red()),
        )
        .with_text("{W}: Target creature gains protection from red until end of turn."),
    )
}
