use crate::helpers::*;
use crate::ids::URBORG_PANTHER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Urborg Panther: {B}, Sacrifice this creature: Destroy target creature blocking it.
// Sacrifice a creature named Feral Shadow, a creature named Breathstealer, and this creature: Search your library for a card named Spirit of the Night, put that card onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        URBORG_PANTHER,
        "Urborg Panther",
        "{2}{B}",
        &["Nightstalker", "Cat"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .in_combat_with_source()
                    .except(ObjectFilter::creature().attacking()),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{B}, Sacrifice this creature: Destroy target creature blocking it."),
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::SacrificeMatching(
                    ObjectFilter::creature().named("Feral Shadow").you_control(),
                ),
                Cost::SacrificeMatching(
                    ObjectFilter::creature()
                        .named("Breathstealer")
                        .you_control(),
                ),
                Cost::SacrificeThis,
            ],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().named("Spirit of the Night"),
                1,
                CardDestination::Battlefield,
            ),
        )
        .with_text("Sacrifice a creature named Feral Shadow, a creature named Breathstealer, and this creature: Search your library for a card named Spirit of the Night, put that card onto the battlefield, then shuffle."),
    )
}
