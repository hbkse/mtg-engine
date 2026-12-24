use crate::helpers::*;
use crate::ids::STENCHSKIPPER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Stenchskipper: Flying
// At the beginning of the end step, if you control no Goblins, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STENCHSKIPPER,
        "Stenchskipper",
        "{3}{B}",
        &["Elemental"],
        6,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        // Rule 603.4: an intervening "if", checked as it would trigger and
        // as it resolves; each end step.
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::Not(Box::new(you_control_one(
                ObjectFilter::permanent().subtype("Goblin"),
            ))),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text(
            "At the beginning of the end step, if you control no Goblins, sacrifice this creature.",
        ),
    )
}
