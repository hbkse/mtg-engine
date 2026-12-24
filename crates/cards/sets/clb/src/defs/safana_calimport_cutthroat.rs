use crate::helpers::*;
use crate::ids::SAFANA_CALIMPORT_CUTTHROAT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Safana, Calimport Cutthroat: Menace
// At the beginning of your end step, if you have the initiative, create a Treasure token. Create three of those tokens instead if you've completed a dungeon.
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    let treasures = |n: u32| Effect::create_tokens(token("clb", token_ids::TREASURE), n);
    CardDefinition::creature(
    SAFANA_CALIMPORT_CUTTHROAT,
    "Safana, Calimport Cutthroat",
    "{2}{B}",
    &["Human", "Rogue"],
    3,
    2,
)
.legendary()
.with_keywords(&[Keyword::Menace, Keyword::ChooseABackground])
.with_ability(
    Ability::triggered_if(
        Trigger::your_end_step(),
        Condition::you_have_the_initiative(),
        vec![],
        Effect::if_else(Condition::completed_dungeon(None), treasures(3), treasures(1)),
    )
    .with_text("At the beginning of your end step, if you have the initiative, create a Treasure token. Create three of those tokens instead if you've completed a dungeon."),
)
}
