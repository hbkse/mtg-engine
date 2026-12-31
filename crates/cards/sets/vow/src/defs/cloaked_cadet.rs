use crate::helpers::creatures_you_control;
use crate::ids::CLOAKED_CADET;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Cloaked Cadet: Training (Whenever this creature attacks with another creature with greater power, put a +1/+1 counter on this creature.)
// Whenever one or more +1/+1 counters are put on one or more Humans you control, draw a card. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLOAKED_CADET, "Cloaked Cadet", "{4}{G}", &["Human", "Ranger"], 2, 4)
        .with_ability(Ability::training())
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::CountersPut)
                        .by(Who::Any)
                        .object(ObjectFilter::permanent().you_control().subtype("Human"))
                        .with(EventPredicate::Counter(CounterKind::PlusOnePlusOne)),
                ),
                vec![],
                Effect::draw(1),
            )
            .triggers_only_once_each_turn()
            .with_text("Whenever one or more +1/+1 counters are put on one or more Humans you control, draw a card. This ability triggers only once each turn."),
        )
}
