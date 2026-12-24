use crate::helpers::*;
use crate::ids::INVINCIBLE_HYMN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Invincible Hymn: Count the number of cards in your library. Your life total becomes that number.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INVINCIBLE_HYMN, "Invincible Hymn", "{6}{W}{W}").spell(
        vec![],
        Effect::SetLifeTotal {
            player: PlayerRef::Controller,
            amount: count(ObjectFilter::card_in_library().you_own()),
        },
    )
}
