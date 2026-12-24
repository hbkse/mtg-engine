use crate::helpers::creatures_you_control;
use crate::ids::PROFTS_EIDETIC_MEMORY;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Proft's Eidetic Memory: When Proft's Eidetic Memory enters, draw a card.
// You have no maximum hand size.
// At the beginning of combat on your turn, if you've drawn more than one card this turn, put X +1/+1 counters on target creature you control, where X is the number of cards you've drawn this turn minus one.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PROFTS_EIDETIC_MEMORY, "Proft's Eidetic Memory", "{1}{U}")
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When Proft's Eidetic Memory enters, draw a card."),
        )
        .with_ability(Ability::Static(StaticAbility::NoMaximumHandSize))
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                Condition::AmountAtLeast {
                    amount: Amount::cards_drawn_this_turn(),
                    n: 2,
                },
                vec![TargetSpec::object(creatures_you_control())],
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Plus(Box::new(Amount::cards_drawn_this_turn()), -1),
                },
            )
            .with_text("At the beginning of combat on your turn, if you've drawn more than one card this turn, put X +1/+1 counters on target creature you control, where X is the number of cards you've drawn this turn minus one."),
        )
}
