use crate::helpers::*;
use crate::ids::LAGOMOS_HAND_OF_HATRED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Lagomos, Hand of Hatred: At the beginning of combat on your turn, create a 2/1 red Elemental creature token with trample and haste. Sacrifice it at the beginning of the next end step.
// {T}: Search your library for a card, put it into your hand, then shuffle. Activate only if five or more creatures died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAGOMOS_HAND_OF_HATRED,
        "Lagomos, Hand of Hatred",
        "{1}{B}{R}",
        &["Human", "Shaman"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("dmu", token_ids::ELEMENTAL_2_1_RED), 1).named("created"),
                at_next_end_step(Effect::sacrifice(Objects::named("created"))),
            ]),
        )
        .with_text("At the beginning of combat on your turn, create a 2/1 red Elemental creature token with trample and haste. Sacrifice it at the beginning of the next end step."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::AmountAtLeast {
                amount: Amount::CountEvents {
                    event: EventFilter::dies(ObjectFilter::creature()),
                    window: Window::ThisTurn,
                },
                n: 5,
            }),
            ..ActivatedAbility::new(
                vec![Cost::Tap],
                vec![],
                Effect::search_library(ObjectFilter::card_in_library(), 1, CardDestination::Hand),
            )
        })
        .with_text("{T}: Search your library for a card, put it into your hand, then shuffle. Activate only if five or more creatures died this turn."),
    )
}
