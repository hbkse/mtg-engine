use crate::helpers::*;
use crate::ids::CAPRICIOUS_EFREET;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Capricious Efreet: At the beginning of your upkeep, choose target nonland permanent you control and up to two target nonland permanents you don't control. Destroy one of them at random.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPRICIOUS_EFREET,
        "Capricious Efreet",
        "{4}{R}{R}",
        &["Efreet"],
        6,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::You),
            vec![
                TargetSpec::object(nonland_permanent()).you_control(),
                // Two players: a permanent you don't control is an opponent's.
                TargetSpec::object(nonland_permanent())
                    .opponent_controls()
                    .up_to(Amount::Fixed(2)),
            ],
            // Rule 608.2b: only the targets still legal are among "them".
            Effect::seq(vec![
                Effect::ChooseAtRandom {
                    among: Objects::EachTarget,
                    filter: ObjectFilter::permanent(),
                    count: 1,
                }.named("chosen"),
                Effect::Destroy(Objects::named("chosen")),
            ]),
        )
        .with_text("At the beginning of your upkeep, choose target nonland permanent you control and up to two target nonland permanents you don't control. Destroy one of them at random."),
    )
}
