use crate::helpers::*;
use crate::ids::HELLS_CARETAKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Hell's Caretaker: {T}, Sacrifice a creature: Return target creature card from your graveyard to the battlefield. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HELLS_CARETAKER,
        "Hell's Caretaker",
        "{3}{B}",
        &["Horror"],
        1,
        1,
    )
    .with_ability({
        let Ability::Activated(mut a) = Ability::activated(
            vec![Cost::Tap, Cost::SacrificeMatching(creatures_you_control())],
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        ) else {
            unreachable!()
        };
        // Rule 602.5b: an activation restriction.
        a.condition = Some(Condition::All(vec![
            Condition::YourTurn,
            Condition::DuringStep(Step::Upkeep),
        ]));
        Ability::Activated(a).with_text("{T}, Sacrifice a creature: Return target creature card from your graveyard to the battlefield. Activate only during your upkeep.")
    })
}
