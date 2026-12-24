use crate::helpers::*;
use crate::ids::DAREDEVIL_DRAGSTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Daredevil Dragster: At end of combat, if this Vehicle attacked or blocked this combat, put a velocity counter on it. Then if it has two or more velocity counters on it, sacrifice it and draw two cards.
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    let velocity = || CounterKind::Named("velocity".to_string());
    let happened = |kind| Condition::Happened {
        event: EventFilter::new(kind).object(ObjectFilter::attached_self()),
        window: Window::ThisCombat,
    };
    CardDefinition::artifact(DAREDEVIL_DRAGSTER, "Daredevil Dragster", "{3}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::EndOfCombat, Who::Any),
                Condition::Any(vec![happened(EventKind::Attacked), happened(EventKind::Blocks)]),
                vec![],
                Effect::seq(vec![
                    put_counters(Objects::This, velocity(), 1),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::Quantity {
                                of: Objects::This,
                                what: Quantity::Counters(velocity()),
                            },
                            n: 2,
                        },
                        Effect::seq(vec![Effect::sacrifice(Objects::This), Effect::draw(2)]),
                    ),
                ]),
            )
            .with_text("At end of combat, if this Vehicle attacked or blocked this combat, put a velocity counter on it. Then if it has two or more velocity counters on it, sacrifice it and draw two cards."),
        )
        .with_ability(Ability::crew(2))
}
