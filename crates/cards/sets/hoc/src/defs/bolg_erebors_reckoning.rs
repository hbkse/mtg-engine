use crate::helpers::*;
use crate::ids::BOLG_EREBORS_RECKONING;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Bolg, Erebor's Reckoning: Trample
// At the beginning of each combat, other Goblins and Orcs you control get +2/+2 until end of turn. Creatures your opponents control get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOLG_EREBORS_RECKONING,
        "Bolg, Erebor's Reckoning",
        "{4}{B}{R}",
        &["Goblin", "Soldier"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::Any),
            vec![],
            Effect::seq(vec![
                Effect::pump(
                    Objects::Matching(
                        ObjectFilter::permanent()
                            .subtype("Goblin")
                            .subtype("Orc")
                            .you_control()
                            .other(),
                    ),
                    2,
                    2,
                ),
                Effect::pump(Objects::Matching(opponents_creatures()), -1, -1),
            ]),
        )
        .with_text("At the beginning of each combat, other Goblins and Orcs you control get +2/+2 until end of turn. Creatures your opponents control get -1/-1 until end of turn."),
    )
}
