use crate::helpers::*;
use crate::ids::RAIYUU_STORMS_EDGE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::turn::Step;

// Raiyuu, Storm's Edge: First strike
// Whenever a Samurai or Warrior you control attacks alone, untap it. If it's the first combat phase of the turn, there is an additional combat phase after this phase.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAIYUU_STORMS_EDGE,
        "Raiyuu, Storm's Edge",
        "{2}{R}{W}",
        &["Human", "Samurai"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::attacks_alone(samurai_or_warrior_you_control()),
            vec![],
            Effect::seq(vec![
                Effect::Untap(Objects::Triggering),
                // Rule 500.8; the first combat phase is the one whose
                // beginning of combat step is the only one this turn.
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::count_this_turn(
                            EventFilter::new(EventKind::StepBegan)
                                .with(EventPredicate::Step(Step::BeginningOfCombat)),
                        ),
                        n: 1,
                    },
                    Effect::additional_combat_phase(),
                ),
            ]),
        )
        .with_text("Whenever a Samurai or Warrior you control attacks alone, untap it. If it's the first combat phase of the turn, there is an additional combat phase after this phase."),
    )
}
