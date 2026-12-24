use crate::helpers::*;
use crate::ids::CRASHING_FOOTFALLS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Crashing Footfalls: Suspend 4—{G} (Rather than cast this card from your hand, pay {G} and exile it with four time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost.)
// Create two 4/4 green Rhino creature tokens with trample.
pub fn card() -> CardDefinition {
    // No mana cost (rules 202.1b, 118.6); green by its color indicator (204).
    CardDefinition::sorcery(CRASHING_FOOTFALLS, "Crashing Footfalls", "")
        .with_color_indicator(&[Color::Green])
        .spell(
            vec![],
            Effect::create_tokens(token("mh1", token_ids::RHINO), 2),
        )
        .suspend(4, "{G}")
}
