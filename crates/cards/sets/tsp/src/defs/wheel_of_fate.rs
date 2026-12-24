use crate::ids::WHEEL_OF_FATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;

// Wheel of Fate: Suspend 4—{1}{R} (Rather than cast this card from your hand, pay {1}{R} and exile it with four time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost.)
// Each player discards their hand, then draws seven cards.
pub fn card() -> CardDefinition {
    // No mana cost (rules 202.1b, 118.6): only cast through suspend.
    CardDefinition::sorcery(WHEEL_OF_FATE, "Wheel of Fate", "")
        .with_color_indicator(&[Color::Red])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::EachPlayer,
                    count: None,
                },
                Effect::DrawCards {
                    player: PlayerRef::EachPlayer,
                    count: Amount::Fixed(7),
                },
            ]),
        )
        .suspend(4, "{1}{R}")
}
