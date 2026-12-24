use crate::helpers::*;
use crate::ids::ALL_OUT_ASSAULT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::turn::Step;

// All-Out Assault: Creatures you control get +1/+1 and have deathtouch.
// When this enchantment enters, if it's your main phase, there is an additional combat phase after this phase followed by an additional main phase. When you next attack this turn, untap each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ALL_OUT_ASSAULT, "All-Out Assault", "{2}{R}{W}{B}")
        .with_ability(Ability::anthem(creatures_you_control(), 1, 1))
        .with_ability(Ability::grant(creatures_you_control(), Keyword::Deathtouch))
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::All(vec![
                    Condition::YourTurn,
                    Condition::Any(vec![
                        Condition::DuringStep(Step::PrecombatMain),
                        Condition::DuringStep(Step::PostcombatMain),
                    ]),
                ]),
                vec![],
                Effect::seq(vec![
                    // Rule 500.8.
                    Effect::additional_combat_and_main_phase(),
                    Effect::delayed(
                        DelayedAt::NextTime(Box::new(Trigger::attack(Who::You, 1))),
                        Effect::Untap(Objects::Matching(creatures_you_control())),
                    )
                    .this_turn(),
                ]),
            )
            .with_text("When this enchantment enters, if it's your main phase, there is an additional combat phase after this phase followed by an additional main phase. When you next attack this turn, untap each creature you control."),
        )
}
