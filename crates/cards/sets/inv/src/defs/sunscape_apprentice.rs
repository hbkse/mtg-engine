use crate::helpers::*;
use crate::ids::SUNSCAPE_APPRENTICE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Sunscape Apprentice: {G}, {T}: Target creature gets +1/+1 until end of turn.
// {U}, {T}: Put target creature you control on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNSCAPE_APPRENTICE,
        "Sunscape Apprentice",
        "{W}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(0, 1, 1),
        )
        .with_text("{G}, {T}: Target creature gets +1/+1 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap],
            vec![TargetSpec::creature().you_control()],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
        )
        .with_text("{U}, {T}: Put target creature you control on top of its owner's library."),
    )
}
