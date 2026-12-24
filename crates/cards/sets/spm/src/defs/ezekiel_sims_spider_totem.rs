use crate::ids::EZEKIEL_SIMS_SPIDER_TOTEM;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Ezekiel Sims, Spider-Totem: Reach
// At the beginning of combat on your turn, target Spider you control gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EZEKIEL_SIMS_SPIDER_TOTEM,
        "Ezekiel Sims, Spider-Totem",
        "{4}{G}",
        &["Spider", "Human", "Advisor"],
        3,
        5,
    )
    .legendary()
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Spider").you_control(),
            )],
            Effect::pump(0, 2, 2),
        )
        .with_text("At the beginning of combat on your turn, target Spider you control gets +2/+2 until end of turn."),
    )
}
