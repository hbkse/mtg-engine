use crate::ids::RAPH_LEO_SIBLING_RIVALS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Raph & Leo, Sibling Rivals: Whenever Raph & Leo attack, if it's the first combat phase of the turn, untap one or two target attacking creatures. After this phase, there is an additional combat phase.
pub fn card() -> CardDefinition {
    let attacking = || TargetSpec::object(ObjectFilter::creature().attacking());
    CardDefinition::creature(
        RAPH_LEO_SIBLING_RIVALS,
        "Raph & Leo, Sibling Rivals",
        "{1}{R/W}{R/W}",
        &["Mutant", "Ninja", "Turtle"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        // Rule 603.4: the first combat phase is the one whose beginning of
        // combat step is the only one this turn.
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::AmountEquals {
                amount: Amount::count_this_turn(
                    EventFilter::new(EventKind::StepBegan)
                        .with(EventPredicate::Step(Step::BeginningOfCombat)),
                ),
                n: 1,
            },
            vec![attacking(), attacking().optional()],
            Effect::seq(vec![
                Effect::Untap(Objects::EachTarget),
                // Rule 500.8.
                Effect::additional_combat_phase(),
            ]),
        )
        .with_text("Whenever Raph & Leo attack, if it's the first combat phase of the turn, untap one or two target attacking creatures. After this phase, there is an additional combat phase."),
    )
}
