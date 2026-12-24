use crate::helpers::*;
use crate::ids::PROFESSOR_HOJO;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Professor Hojo: The first activated ability you activate during your turn that targets a creature you control costs {2} less to activate.
// Whenever one or more creatures you control become the target of an activated ability, draw a card. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROFESSOR_HOJO,
        "Professor Hojo",
        "{1}{G}",
        &["Human", "Scientist"],
        2,
        2,
    )
    .legendary()
    // Rules 602.2b / 601.2f: the cost is determined before this activation
    // is recorded; an earlier one counts with its target as it was then.
    .with_ability(Ability::as_long_as(
        Condition::All(vec![
            Condition::YourTurn,
            Condition::Not(Box::new(Condition::Happened {
                event: EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::You)
                    .with(EventPredicate::TargetedCreatureOf(Who::You)),
                window: Window::ThisTurn,
            })),
        ]),
        StaticAbility::activation_cost_reduction(
            ObjectFilter::in_zone(FilterZone::Any),
            Amount::Fixed(2),
        )
        .that_target(creatures_you_control())
        .activated_by(Who::You),
    ))
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Targeted)
                    .object(creatures_you_control())
                    .with(EventPredicate::TargetedByActivatedAbility),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever one or more creatures you control become the target of an activated ability, draw a card. This ability triggers only once each turn."),
    )
}
