use crate::helpers::*;
use crate::ids::BOOK_BURNING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Book Burning: Any player may have Book Burning deal 6 damage to them. If no one does, target player mills six cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BOOK_BURNING, "Book Burning", "{1}{R}").spell(
        vec![TargetSpec::player()],
        unless_any_player_damaged(
            6,
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(6),
            },
        ),
    )
}
