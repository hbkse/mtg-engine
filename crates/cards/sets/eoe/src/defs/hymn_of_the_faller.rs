use crate::helpers::*;
use crate::ids::HYMN_OF_THE_FALLER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};

// Hymn of the Faller: Surveil 1, then you draw a card and lose 1 life. (To surveil 1, look at the top card of your library. You may put it into your graveyard.)
// Void — If a nonland permanent left the battlefield this turn or a spell was warped this turn, draw another card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HYMN_OF_THE_FALLER, "Hymn of the Faller", "{1}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::surveil(1),
            Effect::draw(1),
            lose(1, PlayerRef::Controller),
            Effect::when(Condition::void(), Effect::draw(1)),
        ]),
    )
}
