use crate::ids::GENJI_GLOVE;
use mtg_engine_core::ability::{Ability, Keyword::DoubleStrike, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Genji Glove: Equipped creature has double strike.
// Whenever equipped creature attacks, if it's the first combat phase of the turn, untap it. After this phase, there is an additional combat phase.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(GENJI_GLOVE, "Genji Glove", "{5}", "{3}")
        .with_ability(Ability::grant(ObjectFilter::attached(), DoubleStrike))
        .with_ability(
            // Rule 603.4: the first combat phase is the one whose beginning
            // of combat step is the only one this turn.
            Ability::triggered_if(
                Trigger::attacks(ObjectFilter::attached()),
                Condition::AmountEquals {
                    amount: Amount::count_this_turn(
                        EventFilter::new(EventKind::StepBegan)
                            .with(EventPredicate::Step(Step::BeginningOfCombat)),
                    ),
                    n: 1,
                },
                vec![],
                Effect::seq(vec![
                    // "Untap it": the attacking creature rides the event.
                    Effect::Untap(Objects::Triggering),
                    // Rule 500.8.
                    Effect::additional_combat_phase(),
                ]),
            )
            .with_text("Whenever equipped creature attacks, if it's the first combat phase of the turn, untap it. After this phase, there is an additional combat phase."),
        )
}
