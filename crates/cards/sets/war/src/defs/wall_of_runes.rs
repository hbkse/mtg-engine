use crate::ids::WALL_OF_RUNES;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Wall of Runes: Defender (This creature can't attack.)
// When this creature enters, scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_RUNES, "Wall of Runes", "{U}", &["Wall"], 0, 4)
        .with_keywords(&[Defender])
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![], Effect::scry(1))
                .with_text("When this creature enters, scry 1."),
        )
}
