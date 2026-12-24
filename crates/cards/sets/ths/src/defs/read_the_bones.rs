use crate::helpers::*;
use crate::ids::READ_THE_BONES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Read the Bones: Scry 2, then draw two cards. You lose 2 life. (To scry 2, look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(READ_THE_BONES, "Read the Bones", "{2}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::scry(2),
            Effect::draw(2),
            lose(2, PlayerRef::Controller),
        ]),
    )
}
