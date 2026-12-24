use crate::helpers::*;
use crate::ids::COUNCILS_DELIBERATION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Council's Deliberation: Draw a card.
// Whenever you scry, if you control an Island, you may exile this card from your graveyard. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COUNCILS_DELIBERATION, "Council's Deliberation", "{1}{U}")
        .spell(vec![], Effect::draw(1))
        .with_ability(
            // Rule 113.6k: it works from the graveyard; 603.4: "if you control
            // an Island" is checked again as it resolves.
            Ability::triggered_from_graveyard(
                Trigger::scries(Who::You),
                Some(control_at_least(
                    ObjectFilter::permanent().subtype("Island"),
                    1,
                )),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::exile(Objects::This).named("exiled"),
                        Effect::when(
                            Condition::AmountAtLeast {
                                amount: Amount::named("exiled"),
                                n: 1,
                            },
                            Effect::draw(1),
                        ),
                    ])),
                },
            )
            .with_text("Whenever you scry, if you control an Island, you may exile this card from your graveyard. If you do, draw a card."),
        )
}
