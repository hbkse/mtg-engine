use crate::helpers::*;
use crate::ids::INSECTOID_EXTERMINATOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Insectoid Exterminator: Flying
// Disappear — At the beginning of your end step, if a permanent left the battlefield under your control this turn, scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INSECTOID_EXTERMINATOR,
        "Insectoid Exterminator",
        "{2}{B}",
        &["Insect", "Mutant"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_if(Trigger::your_end_step(), disappear(), vec![], Effect::scry(1))
            .with_text("Disappear — At the beginning of your end step, if a permanent left the battlefield under your control this turn, scry 1."),
    )
}
