use crate::helpers::*;
use crate::ids::MORDOR_MUSTER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Mordor Muster: You draw a card and you lose 1 life.
// Amass Orcs 1. (Put a +1/+1 counter on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MORDOR_MUSTER, "Mordor Muster", "{1}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(1),
            lose(1, PlayerRef::Controller),
            Effect::amass_you("Orc", 1),
        ]),
    )
}
