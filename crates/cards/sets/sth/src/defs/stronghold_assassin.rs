use crate::helpers::*;
use crate::ids::STRONGHOLD_ASSASSIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stronghold Assassin: {T}, Sacrifice a creature: Destroy target nonblack creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STRONGHOLD_ASSASSIN,
        "Stronghold Assassin",
        "{1}{B}{B}",
        &["Phyrexian", "Zombie", "Assassin"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeMatching(creatures_you_control())],
            vec![TargetSpec::object(
                ObjectFilter::creature().not_color(Color::Black),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{T}, Sacrifice a creature: Destroy target nonblack creature."),
    )
}
