use crate::ids::MERFOLK_ASSASSIN;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Merfolk Assassin: {T}: Destroy target creature with islandwalk.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERFOLK_ASSASSIN,
        "Merfolk Assassin",
        "{U}{U}",
        &["Merfolk", "Assassin"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Islandwalk),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{T}: Destroy target creature with islandwalk."),
    )
}
