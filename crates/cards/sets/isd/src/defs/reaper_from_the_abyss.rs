use crate::ids::REAPER_FROM_THE_ABYSS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

use mtg_engine_core::turn::Step;

// Reaper from the Abyss: Flying
// Morbid — At the beginning of each end step, if a creature died this turn, destroy target non-Demon creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(REAPER_FROM_THE_ABYSS, "Reaper from the Abyss", "{3}{B}{B}{B}", &["Demon"], 6, 6)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::creature_died_this_turn(),
                vec![TargetSpec::object(ObjectFilter::creature().not_subtype("Demon"))],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("Morbid — At the beginning of each end step, if a creature died this turn, destroy target non-Demon creature."),
        )
}
