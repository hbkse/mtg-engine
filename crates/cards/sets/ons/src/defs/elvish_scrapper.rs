use crate::helpers::*;
use crate::ids::ELVISH_SCRAPPER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elvish Scrapper: {G}, {T}, Sacrifice this creature: Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELVISH_SCRAPPER, "Elvish Scrapper", "{G}", &["Elf"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{G}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(Artifact),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{G}, {T}, Sacrifice this creature: Destroy target artifact."),
        )
}
