use crate::ids::LIGHTHOUSE_CHRONOLOGIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::Step;

// Lighthouse Chronologist: Level up {U} ({U}: Put a level counter on this. Level up only as a sorcery.)
// LEVEL 4-6
// 2/4
// LEVEL 7+
// 3/5
// At the beginning of each end step, if it's not your turn, take an extra turn after this one.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIGHTHOUSE_CHRONOLOGIST,
        "Lighthouse Chronologist",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .with_ability(Ability::level_up("{U}"))
    .level_band(4, Some(6), 2, 4, vec![])
    .level_band(
        7,
        None,
        3,
        5,
        vec![Ability::triggered(
            // Each end step that isn't yours (rule 513.1a).
            Trigger::step_begins(Step::End, Who::Opponent),
            vec![],
            Effect::ExtraTurn {
                player: PlayerRef::Controller,
                rules: vec![],
            },
        )
        .with_text("At the beginning of each end step, if it's not your turn, take an extra turn after this one.")],
    )
}
