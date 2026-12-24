use crate::helpers::*;
use crate::ids::LOXODON_MYSTIC;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Loxodon Mystic: {W}, {T}: Tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOXODON_MYSTIC,
        "Loxodon Mystic",
        "{3}{W}{W}",
        &["Elephant", "Cleric"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{W}, {T}: Tap target creature."),
    )
}
