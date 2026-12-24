use crate::helpers::*;
use crate::ids::SMOKE_BOMB;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Smoke Bomb: Flash
// All creatures have shroud. (They can't be the targets of spells or abilities.)
// At the beginning of your upkeep, sacrifice this artifact. When you do, target creature you control can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SMOKE_BOMB, "Smoke Bomb", "{3}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::grant(ObjectFilter::creature(), Keyword::Shroud))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::You),
                vec![],
                Effect::seq(vec![
                    Effect::sacrifice(Objects::This).named("sacrificed"),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("sacrificed"),
                            n: 1,
                        },
                        // Rule 603.12: the target is chosen after the sacrifice.
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::creature().you_control()],
                            effect: Box::new(Effect::restrict(
                                Objects::Target(0),
                                Restriction::CantBeBlocked,
                            )),
                        },
                    ),
                ]),
            )
            .with_text("At the beginning of your upkeep, sacrifice this artifact. When you do, target creature you control can't be blocked this turn."),
        )
}
