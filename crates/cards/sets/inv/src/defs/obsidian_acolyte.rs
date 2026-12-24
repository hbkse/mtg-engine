use crate::helpers::*;
use crate::ids::OBSIDIAN_ACOLYTE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Obsidian Acolyte: Protection from black
// {W}: Target creature gains protection from black until end of turn.
pub fn card() -> CardDefinition {
    let from_black =
        || Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(Color::Black));
    CardDefinition::creature(
        OBSIDIAN_ACOLYTE,
        "Obsidian Acolyte",
        "{1}{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(from_black())
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![TargetSpec::creature()],
            Effect::gain_ability(Objects::Target(0), from_black()),
        )
        .with_text("{W}: Target creature gains protection from black until end of turn."),
    )
}
