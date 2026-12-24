use crate::ids::RESURGENT_BELIEF;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Resurgent Belief: Suspend 2—{1}{W} (Rather than cast this card from your hand, pay {1}{W} and exile it with two time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost.)
// Return all enchantment cards from your graveyard to the battlefield. (Auras with nothing to enchant remain in your graveyard.)
pub fn card() -> CardDefinition {
    // No mana cost (rules 202.1b, 118.6); its color comes from its color
    // indicator (204).
    CardDefinition::sorcery(RESURGENT_BELIEF, "Resurgent Belief", "")
        .with_color_indicator(&[Color::White])
        .spell(
            vec![],
            Effect::put_onto_battlefield(Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Enchantment)
                    .you_control(),
            )),
        )
        .suspend(2, "{1}{W}")
}
