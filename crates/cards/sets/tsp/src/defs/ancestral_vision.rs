use crate::ids::ANCESTRAL_VISION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Ancestral Vision: Suspend 4—{U} (Rather than cast this card from your hand, pay {U} and exile it with four time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost.)
// Target player draws three cards.
pub fn card() -> CardDefinition {
    // No mana cost (rules 202.1b, 118.6): it's only ever cast through
    // suspend; its color comes from its color indicator (204).
    CardDefinition::sorcery(ANCESTRAL_VISION, "Ancestral Vision", "")
        .with_color_indicator(&[Color::Blue])
        .spell(
            vec![TargetSpec::player()],
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(3),
            },
        )
        .suspend(4, "{U}")
}
