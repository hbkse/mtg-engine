use crate::helpers::*;
use crate::ids::TETZIMOC_PRIMAL_DEATH;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword::Deathtouch, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Tetzimoc, Primal Death: Deathtouch
// {B}, Reveal this card from your hand: Put a prey counter on target creature. Activate only during your turn.
// When Tetzimoc enters, destroy each creature your opponents control with a prey counter on it.
pub fn card() -> CardDefinition {
    let prey = || CounterKind::Named("prey".to_string());
    CardDefinition::creature(
        TETZIMOC_PRIMAL_DEATH,
        "Tetzimoc, Primal Death",
        "{4}{B}{B}",
        &["Elder", "Dinosaur"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Deathtouch])
    // Rule 113.6j: the reveal cost makes it work from the hand.
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::YourTurn),
            ..ActivatedAbility::new(
                vec![mana("{B}"), Cost::RevealThis],
                vec![TargetSpec::creature()],
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: prey(),
                    count: Amount::Fixed(1),
                },
            )
        })
        .with_text("{B}, Reveal this card from your hand: Put a prey counter on target creature. Activate only during your turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature()
                    .controlled_by(ControllerFilter::Opponent)
                    .with_counter(prey()),
            )),
        )
        .with_text("When Tetzimoc enters, destroy each creature your opponents control with a prey counter on it."),
    )
}
