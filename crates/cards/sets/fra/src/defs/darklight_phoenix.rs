use crate::ids::DARKLIGHT_PHOENIX;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::turn::Step;

// Darklight Phoenix: Flying, haste At the beginning of combat on your turn, if two or more creatures died this turn, return this card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARKLIGHT_PHOENIX,
        "Darklight Phoenix",
        "{3}{B}",
        &["Phoenix"],
        3,
        2,
    )
    .with_keywords(&[Flying, Haste])
    .with_ability(
        Ability::triggered_from_graveyard(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            Some(Condition::AmountAtLeast {
                amount: Amount::creatures_died_this_turn(),
                n: 2,
            }),
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::This,
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("At the beginning of combat on your turn, if two or more creatures died this turn, return this card from your graveyard to the battlefield."),
    )
}
