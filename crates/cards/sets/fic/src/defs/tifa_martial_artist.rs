use crate::helpers::*;
use crate::ids::TIFA_MARTIAL_ARTIST;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::turn::Step;

// Tifa, Martial Artist: Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you attacked this combat.)
// Whenever one or more creatures you control with power 7 or greater deal combat damage to a player, untap all creatures you control. If it's the first combat phase of your turn, there is an additional combat phase after this phase.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIFA_MARTIAL_ARTIST,
        "Tifa, Martial Artist",
        "{1}{R}{G}{W}",
        &["Human", "Monk"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::melee())
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(creatures_you_control().min_power(7)),
            ),
            vec![],
            Effect::seq(vec![
                Effect::Untap(Objects::Matching(creatures_you_control())),
                // Rule 500.8; the first combat phase is the one whose
                // beginning of combat step is the only one this turn.
                Effect::when(
                    Condition::All(vec![
                        Condition::YourTurn,
                        Condition::AmountEquals {
                            amount: Amount::count_this_turn(
                                EventFilter::new(EventKind::StepBegan)
                                    .with(EventPredicate::Step(Step::BeginningOfCombat)),
                            ),
                            n: 1,
                        },
                    ]),
                    Effect::additional_combat_phase(),
                ),
            ]),
        )
        .with_text("Whenever one or more creatures you control with power 7 or greater deal combat damage to a player, untap all creatures you control. If it's the first combat phase of your turn, there is an additional combat phase after this phase."),
    )
}
