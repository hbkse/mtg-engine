use crate::helpers::*;
use crate::ids::SATYR_PIPER;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Satyr Piper: {3}{G}: Target creature must be blocked this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SATYR_PIPER,
        "Satyr Piper",
        "{2}{G}",
        &["Satyr", "Rogue"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}")],
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::must_be_blocked_if_able()),
        )
        .with_text("{3}{G}: Target creature must be blocked this turn if able."),
    )
}
