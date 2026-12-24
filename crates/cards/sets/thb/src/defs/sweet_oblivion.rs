use crate::ids::SWEET_OBLIVION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Sweet Oblivion: Target player mills four cards.
// Escape—{3}{U}, Exile four other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SWEET_OBLIVION, "Sweet Oblivion", "{1}{U}")
        .spell(
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(4),
            },
        )
        .with_ability(Ability::escape("{3}{U}", 4))
}
