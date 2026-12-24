use crate::ids::ANOINTED_DEACON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Anointed Deacon: At the beginning of combat on your turn, you may have target Vampire get +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANOINTED_DEACON,
        "Anointed Deacon",
        "{4}{B}",
        &["Vampire", "Cleric"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(ObjectFilter::permanent().subtype("Vampire"))],
            Effect::Optional {
                effect: Box::new(Effect::pump(0, 2, 0)),
            },
        )
        .with_text("At the beginning of combat on your turn, you may have target Vampire get +2/+0 until end of turn."),
    )
}
