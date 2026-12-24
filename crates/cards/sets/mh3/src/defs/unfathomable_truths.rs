use crate::helpers::*;
use crate::ids::UNFATHOMABLE_TRUTHS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Unfathomable Truths: Devoid (This card has no color.)
// Draw three cards and create a 0/1 colorless Eldrazi Spawn creature token with "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNFATHOMABLE_TRUTHS, "Unfathomable Truths", "{4}{U}")
        .devoid()
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::draw(3),
                Effect::create_tokens(token("mh3", token_ids::ELDRAZI_SPAWN), 1),
            ]),
        )
}
