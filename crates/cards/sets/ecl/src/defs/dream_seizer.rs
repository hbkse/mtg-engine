use crate::helpers::*;
use crate::ids::DREAM_SEIZER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Dream Seizer: Flying
// When this creature enters, you may blight 1. If you do, each opponent discards a card. (To blight 1, put a -1/-1 counter on a creature you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAM_SEIZER,
        "Dream Seizer",
        "{3}{B}",
        &["Faerie", "Rogue"],
        3,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::may_blight(
            1,
            discard_for(1, PlayerRef::EachOpponent),
        ))
        .with_text("When this creature enters, you may blight 1. If you do, each opponent discards a card."),
    )
}
