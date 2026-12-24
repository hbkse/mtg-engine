use crate::helpers::*;
use crate::ids::HECKLING_FIENDS;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Heckling Fiends: {2}{R}: Target creature attacks this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HECKLING_FIENDS,
        "Heckling Fiends",
        "{2}{R}",
        &["Devil"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}")],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::attacks_this_turn_if_able()),
        )
        .with_text("{2}{R}: Target creature attacks this turn if able."),
    )
}
