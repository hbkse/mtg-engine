use crate::helpers::*;
use crate::ids::FINEST_HOUR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::event::EventPredicate;
use mtg_engine_core::turn::Step;

// Finest Hour: Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
// Whenever a creature you control attacks alone, if it's the first combat phase of the turn, untap that creature. After this phase, there is an additional combat phase.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FINEST_HOUR, "Finest Hour", "{2}{G}{W}{U}")
        .with_ability(Ability::exalted())
        .with_ability(
            // Rule 603.4: the first combat phase is the one whose beginning
            // of combat step is the only one this turn.
            Ability::triggered_if(
                Trigger::attacks_alone(creatures_you_control()),
                Condition::AmountEquals {
                    amount: Amount::count_this_turn(
                        EventFilter::new(EventKind::StepBegan)
                            .with(EventPredicate::Step(Step::BeginningOfCombat)),
                    ),
                    n: 1,
                },
                vec![],
                Effect::seq(vec![
                    Effect::Untap(Objects::Triggering),
                    Effect::additional_combat_phase(),
                ]),
            )
            .with_text("Whenever a creature you control attacks alone, if it's the first combat phase of the turn, untap that creature. After this phase, there is an additional combat phase."),
        )
}
