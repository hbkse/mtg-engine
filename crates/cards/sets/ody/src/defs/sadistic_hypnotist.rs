use crate::helpers::*;
use crate::ids::SADISTIC_HYPNOTIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sadistic Hypnotist: Sacrifice a creature: Target player discards two cards. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SADISTIC_HYPNOTIST,
        "Sadistic Hypnotist",
        "{3}{B}{B}",
        &["Human", "Minion"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(ObjectFilter::creature())],
            vec![TargetSpec::player()],
            discard_for(2, PlayerRef::Target(0)),
        )
        .activate_only_as_sorcery()
        .with_text(
            "Sacrifice a creature: Target player discards two cards. Activate only as a sorcery.",
        ),
    )
}
