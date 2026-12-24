use crate::helpers::*;
use crate::ids::ARCHMAGE_ASCENSION;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Archmage Ascension: At the beginning of each end step, if you drew two or more cards this turn, you may put a quest counter on this enchantment.
// As long as this enchantment has six or more quest counters on it, if you would draw a card, you may instead search your library for a card, put that card into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ARCHMAGE_ASCENSION, "Archmage Ascension", "{2}{U}")
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                drawn_two_this_turn(),
                vec![],
                Effect::Optional {
                    effect: Box::new(put_counters(Objects::This, named("quest"), 1)),
                },
            )
            .with_text("At the beginning of each end step, if you drew two or more cards this turn, you may put a quest counter on this enchantment."),
        )
        .with_ability(Ability::as_long_as(
            Condition::AmountAtLeast {
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(named("quest")),
                },
                n: 6,
            },
            StaticAbility::Replace {
                event: ProposedEvent::Draw {
                    who: Who::You,
                    condition: None,
                    already_drawn: 0,
                },
                instead: Instead::Optional(Box::new(Instead::Effect(Box::new(
                    Effect::search_library(
                        ObjectFilter::card_in_library(),
                        1,
                        CardDestination::Hand,
                    ),
                )))),
            },
        ))
}
