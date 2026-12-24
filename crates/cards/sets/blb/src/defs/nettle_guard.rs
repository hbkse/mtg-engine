use crate::helpers::*;
use crate::ids::NETTLE_GUARD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Nettle Guard: Valiant — Whenever this creature becomes the target of a spell or ability you control for the first time each turn, it gets +0/+2 until end of turn.
// {1}, Sacrifice this creature: Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NETTLE_GUARD,
        "Nettle Guard",
        "{1}{W}",
        &["Mouse", "Soldier"],
        3,
        1,
    )
    .with_ability(valiant(
        vec![],
        Effect::pump_self(0, 2),
        "Valiant — Whenever this creature becomes the target of a spell or ability you control for the first time each turn, it gets +0/+2 until end of turn.",
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::SacrificeThis],
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{1}, Sacrifice this creature: Destroy target artifact or enchantment."),
    )
}
