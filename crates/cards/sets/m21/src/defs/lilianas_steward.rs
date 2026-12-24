use crate::helpers::*;
use crate::ids::LILIANAS_STEWARD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Liliana's Steward: {T}, Sacrifice this creature: Target opponent discards a card. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LILIANAS_STEWARD,
        "Liliana's Steward",
        "{B}",
        &["Zombie"],
        1,
        2,
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::opponent()],
            discard_for(1, PlayerRef::Target(0)),
        )
        .with_text("{T}, Sacrifice this creature: Target opponent discards a card. Activate only as a sorcery."),
    )
}
