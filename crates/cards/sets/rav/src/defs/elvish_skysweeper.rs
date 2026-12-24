use crate::helpers::*;
use crate::ids::ELVISH_SKYSWEEPER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elvish Skysweeper: {4}{G}, Sacrifice a creature: Destroy target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_SKYSWEEPER,
        "Elvish Skysweeper",
        "{G}",
        &["Elf", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{4}{G}"),
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{4}{G}, Sacrifice a creature: Destroy target creature with flying."),
    )
}
