use crate::helpers::*;
use crate::ids::BLOCKADE_RUNNER;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Blockade Runner: {U}: This creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOCKADE_RUNNER,
        "Blockade Runner",
        "{3}{U}",
        &["Merfolk"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::restrict(Objects::This, Restriction::CantBeBlocked),
        )
        .with_text("{U}: This creature can't be blocked this turn."),
    )
}
