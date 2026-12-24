use crate::ids::SULTAI_ASCENDANCY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

use mtg_engine_core::turn::Step;

// Sultai Ascendancy: At the beginning of your upkeep, surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SULTAI_ASCENDANCY, "Sultai Ascendancy", "{B}{G}{U}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::You),
            vec![],
            Effect::surveil(2),
        )
        .with_text("At the beginning of your upkeep, surveil 2."),
    )
}
