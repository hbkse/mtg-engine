use crate::helpers::*;
use crate::ids::NOVICE_DISSECTOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Novice Dissector: {1}, Sacrifice another creature: Put a +1/+1 counter on target creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOVICE_DISSECTOR,
        "Novice Dissector",
        "{3}{B}",
        &["Troll", "Warlock"],
        3,
        3,
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![TargetSpec::creature()],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("{1}, Sacrifice another creature: Put a +1/+1 counter on target creature. Activate only as a sorcery."),
    )
}
