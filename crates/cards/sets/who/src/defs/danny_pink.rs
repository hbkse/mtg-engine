use crate::helpers::creatures_you_control;
use crate::ids::DANNY_PINK;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Danny Pink: Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with lesser power.)
// Creatures you control have "Whenever one or more counters are put on this creature for the first time each turn, draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::creature(DANNY_PINK, "Danny Pink", "{3}{U}", &["Human", "Soldier", "Advisor"], 4, 3)
        .legendary()
        .with_ability(Ability::mentor())
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: creatures_you_control(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::On(
                        EventFilter::new(EventKind::CountersPut)
                            .object(ObjectFilter::attached_self())
                            .with(EventPredicate::NthAboutObject(1)),
                    ),
                    vec![],
                    Effect::draw(1),
                )
                .with_text("Whenever one or more counters are put on this creature for the first time each turn, draw a card."),
            ),
        }))
}
