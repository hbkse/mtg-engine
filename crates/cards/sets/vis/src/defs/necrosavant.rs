use crate::helpers::*;
use crate::ids::NECROSAVANT;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::turn::Step;

// Necrosavant: {3}{B}{B}, Sacrifice a creature: Return this card from your graveyard to the battlefield. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NECROSAVANT,
        "Necrosavant",
        "{3}{B}{B}{B}",
        &["Zombie", "Giant"],
        5,
        5,
    )
    .with_ability(graveyard_ability(
        vec![
            mana("{3}{B}{B}"),
            Cost::SacrificeMatching(creatures_you_control()),
        ],
        Effect::PutOntoBattlefield {
            what: Objects::This,
            owner_controls: true,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
        Some(Condition::All(vec![
            Condition::YourTurn,
            Condition::DuringStep(Step::Upkeep),
        ])),
        "{3}{B}{B}, Sacrifice a creature: Return this card from your graveyard to the battlefield. Activate only during your upkeep.",
    ))
}
