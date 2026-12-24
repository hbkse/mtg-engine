use crate::helpers::*;
use crate::ids::GLAVA_FIVE_ADVENTS_MAGE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Glava, Five-Advents Mage: Whenever you cast a permanent spell with {X} in its mana cost or activate an ability with {X} in its activation cost that isn't a mana ability, you may have the value of X become 5. Do this only once each turn.
pub fn card() -> CardDefinition {
    // Rule 107.3: X of that spell or ability, on the stack.
    let x_becomes_5 = |of: Objects| Effect::SetXOf {
        of,
        value: Amount::Fixed(5),
    };
    CardDefinition::creature(
        GLAVA_FIVE_ADVENTS_MAGE,
        "Glava, Five-Advents Mage",
        "{5}{G}{G}",
        &["Human", "Wizard"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        // Rule 603.2h: once X became 5 this turn, it no longer triggers.
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::you_cast(
                    ObjectFilter::spell()
                        .any_type(&CardType::PERMANENT_TYPES)
                        .x_in_mana_cost(),
                ),
                Trigger::On(
                    EventFilter::new(EventKind::AbilityActivated)
                        .by(Who::You)
                        .with(EventPredicate::XInCost),
                ),
            ]),
            vec![],
            // The spell is what triggered it; the ability is the other
            // object of its activation.
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::DoneOnceThisTurn,
                    x_becomes_5(Objects::Triggering),
                    x_becomes_5(Objects::TriggeringOther),
                ])),
            },
        )
        .do_only_once_each_turn()
        .with_text("Whenever you cast a permanent spell with {X} in its mana cost or activate an ability with {X} in its activation cost that isn't a mana ability, you may have the value of X become 5. Do this only once each turn."),
    )
}
