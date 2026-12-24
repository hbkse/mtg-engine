use crate::ids::TASHAS_HIDEOUS_LAUGHTER;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Tasha's Hideous Laughter: Each opponent exiles cards from the top of their library until that player has exiled cards with total mana value 20 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        TASHAS_HIDEOUS_LAUGHTER,
        "Tasha's Hideous Laughter",
        "{1}{U}{U}",
    )
    .spell(
        vec![],
        Effect::ForEachPlayer {
            players: PlayerRef::EachOpponent,
            effect: Box::new(Effect::ExileFromTopUntil {
                player: PlayerRef::ThatPlayer,
                until: ExileUntil::TotalManaValueAtLeast(Amount::Fixed(20)),
                with_source: false,
            }),
        },
    )
}
