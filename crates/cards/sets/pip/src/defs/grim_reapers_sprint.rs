use crate::helpers::*;
use crate::ids::GRIM_REAPERS_SPRINT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Grim Reaper's Sprint: Morbid — This spell costs {3} less to cast if a creature died this turn.
// Enchant creature
// When this Aura enters, untap each creature you control. If it's your main phase, there is an additional combat phase after this phase.
// Enchanted creature gets +2/+2 and has haste.
pub fn card() -> CardDefinition {
    CardDefinition::aura(GRIM_REAPERS_SPRINT, "Grim Reaper's Sprint", "{4}{R}", ObjectFilter::creature())
        .with_ability(Ability::CostsLess {
            amount: 3,
            per: None,
            condition: Some(Condition::creature_died_this_turn()),
        })
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::seq(vec![
                    Effect::Untap(Objects::Matching(creatures_you_control())),
                    // Rule 500.8.
                    Effect::when(
                        Condition::All(vec![
                            Condition::YourTurn,
                            Condition::Any(vec![
                                Condition::DuringStep(Step::PrecombatMain),
                                Condition::DuringStep(Step::PostcombatMain),
                            ]),
                        ]),
                        Effect::additional_combat_phase(),
                    ),
                ]),
            )
            .with_text("When this Aura enters, untap each creature you control. If it's your main phase, there is an additional combat phase after this phase."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Haste))
}
