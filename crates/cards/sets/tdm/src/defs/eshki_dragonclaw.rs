use crate::helpers::*;
use crate::ids::ESHKI_DRAGONCLAW;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Creature;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Eshki Dragonclaw: Vigilance, trample, ward {1}
// At the beginning of combat on your turn, if you've cast both a creature spell and a noncreature spell this turn, draw a card and put two +1/+1 counters on Eshki Dragonclaw.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ESHKI_DRAGONCLAW,
        "Eshki Dragonclaw",
        "{1}{G}{U}{R}",
        &["Human", "Warrior"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Trample])
    .with_ability(Ability::ward("{1}", 0))
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            Condition::All(vec![
                Condition::happened_this_turn(EventFilter::cast(
                    Who::You,
                    ObjectFilter::spell().with_type(Creature),
                )),
                Condition::happened_this_turn(EventFilter::cast(Who::You, noncreature_spell())),
            ]),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(2),
                },
            ]),
        )
        .with_text("At the beginning of combat on your turn, if you've cast both a creature spell and a noncreature spell this turn, draw a card and put two +1/+1 counters on Eshki Dragonclaw."),
    )
}
