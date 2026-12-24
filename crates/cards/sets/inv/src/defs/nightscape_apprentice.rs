use crate::helpers::*;
use crate::ids::NIGHTSCAPE_APPRENTICE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Nightscape Apprentice: {U}, {T}: Put target creature you control on top of its owner's library.
// {R}, {T}: Target creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHTSCAPE_APPRENTICE,
        "Nightscape Apprentice",
        "{B}",
        &["Zombie", "Wizard"],
        1,
        1,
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
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
        )
        .with_text("{R}, {T}: Target creature gains first strike until end of turn."),
    )
}
