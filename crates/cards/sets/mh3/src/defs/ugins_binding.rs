use crate::helpers::*;
use crate::ids::UGINS_BINDING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ugin's Binding: Devoid (This card has no color.)
// Return target nonland permanent you don't control to its owner's hand.
// Whenever you cast a colorless spell with mana value 7 or greater, you may exile this card from your graveyard. When you do, return each nonland permanent you don't control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UGINS_BINDING, "Ugin's Binding", "{2}{U}")
        .devoid()
        .spell(
            vec![TargetSpec::object(nonland_permanent().opponent_controls())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        // Rule 113.6k: it works from the graveyard.
        .with_ability(
            Ability::triggered_from_graveyard(
                Trigger::you_cast(ObjectFilter::spell().colorless().min_mana_value(7)),
                None,
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        // Only while it's still there (rule 400.7).
                        Effect::exile(Objects::Matching(ObjectFilter::card_in_graveyard().this()))
                            .named("exiled"),
                        // Rule 603.12: "when you do".
                        Effect::when(
                            Condition::AmountAtLeast {
                                amount: Amount::named("exiled"),
                                n: 1,
                            },
                            Effect::ReflexiveTrigger {
                                targets: vec![],
                                effect: Box::new(Effect::ReturnToHand(Objects::Matching(
                                    nonland_permanent().opponent_controls(),
                                ))),
                            },
                        ),
                    ])),
                },
            )
            .with_text("Whenever you cast a colorless spell with mana value 7 or greater, you may exile this card from your graveyard. When you do, return each nonland permanent you don't control to its owner's hand."),
        )
}
