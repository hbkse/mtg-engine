use crate::helpers::*;
use crate::ids::SKIRSDAG_FLAYER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Skirsdag Flayer: {3}{B}, {T}, Sacrifice a Human: Destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKIRSDAG_FLAYER,
        "Skirsdag Flayer",
        "{1}{B}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{3}{B}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().you_control().subtype("Human")),
            ],
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{3}{B}, {T}, Sacrifice a Human: Destroy target creature."),
    )
}
