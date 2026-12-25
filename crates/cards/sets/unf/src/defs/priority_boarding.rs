use crate::helpers::*;
use crate::ids::PRIORITY_BOARDING;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayUntil, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Priority Boarding: Whenever you roll a die, you may reveal the top card of your library. Do this only once each turn. Whenever you reveal a card with mana value less than the result this way, you may exile it. If you do, you may play it this turn.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    // "Mana value less than the result".
    let cheaper = Condition::AmountAtLeast {
        amount: Amount::Minus(
            Box::new(Amount::EventAmount),
            Box::new(Amount::Quantity {
                of: Objects::named("revealed"),
                what: Quantity::ManaValue,
            }),
        ),
        n: 1,
    };
    // Rule 603.12: "whenever you reveal a card ... this way".
    let exile = Effect::ReflexiveTrigger {
        targets: vec![],
        effect: Box::new(Effect::Optional {
            effect: Box::new(Effect::seq(vec![
                Effect::exile(Objects::named("revealed")).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: false,
                    terms: Default::default(),
                },
            ])),
        }),
    };
    CardDefinition::enchantment(PRIORITY_BOARDING, "Priority Boarding", "{2}{R}").with_ability(
        // Rule 603.2h: once a card is revealed this turn, it triggers no more.
        Ability::triggered(
            Trigger::rolls_a_die(Who::You, vec![]),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::DoneOnceThisTurn,
                    Effect::Reveal(top()).named("revealed"),
                    Effect::when(
                        Condition::All(vec![one_exists(
                            ObjectFilter::card_in_library().among(Objects::named("revealed")),
                        ), cheaper]),
                        exile,
                    ),
                ])),
            },
        )
        .with_text("Whenever you roll a die, you may reveal the top card of your library. Do this only once each turn. Whenever you reveal a card with mana value less than the result this way, you may exile it. If you do, you may play it this turn.")
        .do_only_once_each_turn(),
    )
}
