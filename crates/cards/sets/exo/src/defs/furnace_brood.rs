use crate::helpers::*;
use crate::ids::FURNACE_BROOD;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Furnace Brood: {R}: Target creature can't be regenerated this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FURNACE_BROOD,
        "Furnace Brood",
        "{3}{R}",
        &["Elemental"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBeRegenerated),
        )
        .with_text("{R}: Target creature can't be regenerated this turn."),
    )
}
