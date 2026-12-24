use crate::helpers::*;
use crate::ids::SHAILE_DEAN_OF_RADIANCE_EMBROSE_DEAN_OF_SHADOW;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{EventRole, ObjectFilter, TargetSpec};

// Shaile, Dean of Radiance: Flying, vigilance
// {T}: Put a +1/+1 counter on each creature that entered the battlefield under your control this turn.
// // Embrose, Dean of Shadow: {T}: Put a +1/+1 counter on another target creature, then Embrose deals 2 damage to that creature.
// Whenever a creature you control with a +1/+1 counter on it dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHAILE_DEAN_OF_RADIANCE_EMBROSE_DEAN_OF_SHADOW,
        "Shaile, Dean of Radiance",
        "{1}{W}",
        &["Bird", "Cleric"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::PutCounters {
                // Rule 400.7: entered under your control, not "you control now".
                on: Objects::Matching(ObjectFilter::creature().events_this_turn(
                    EventFilter::new(EventKind::Entered)
                        .with(EventPredicate::ControlledThen(Who::You)),
                    EventRole::Object,
                )),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
            },
        )
        .with_text("{T}: Put a +1/+1 counter on each creature that entered the battlefield under your control this turn."),
    )
    .with_modal_back_face(
        CardDefinition::creature(
            SHAILE_DEAN_OF_RADIANCE_EMBROSE_DEAN_OF_SHADOW,
            "Embrose, Dean of Shadow",
            "{2}{B}{B}",
            &["Human", "Warlock"],
            4,
            4,
        )
        .legendary()
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::creature().other())],
                Effect::seq(vec![
                    plus_one_counter_on(Objects::Target(0)),
                    Effect::damage(2, 0),
                ]),
            )
            .with_text("{T}: Put a +1/+1 counter on another target creature, then Embrose deals 2 damage to that creature."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control().with_counter(CounterKind::PlusOnePlusOne)),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever a creature you control with a +1/+1 counter on it dies, draw a card."),
        ),
    )
}
