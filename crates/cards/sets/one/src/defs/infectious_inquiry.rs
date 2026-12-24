use crate::helpers::*;
use crate::ids::INFECTIOUS_INQUIRY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Infectious Inquiry: You draw two cards and you lose 2 life. Each opponent gets a poison counter.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INFECTIOUS_INQUIRY, "Infectious Inquiry", "{2}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(2),
            lose(2, PlayerRef::Controller),
            Effect::poison_counters(PlayerRef::EachOpponent, 1),
        ]),
    )
}
