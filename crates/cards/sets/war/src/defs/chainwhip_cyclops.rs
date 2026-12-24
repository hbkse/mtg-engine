use crate::helpers::*;
use crate::ids::CHAINWHIP_CYCLOPS;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::*;

// Chainwhip Cyclops: {3}{R}: Target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAINWHIP_CYCLOPS,
        "Chainwhip Cyclops",
        "{4}{R}",
        &["Cyclops", "Warrior"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{R}")],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("{3}{R}: Target creature can't block this turn."),
    )
}
