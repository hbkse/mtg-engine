use crate::ids::PROLOGUE_TO_PHYRESIS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Prologue to Phyresis: Each opponent gets a poison counter.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PROLOGUE_TO_PHYRESIS, "Prologue to Phyresis", "{1}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::poison_counters(PlayerRef::EachOpponent, 1),
            Effect::draw(1),
        ]),
    )
}
