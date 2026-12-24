use crate::helpers::*;
use crate::ids::WARLORDS_FURY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Warlord's Fury: Creatures you control gain first strike until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WARLORDS_FURY, "Warlord's Fury", "{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control()),
                Keyword::FirstStrike,
            ),
            Effect::draw(1),
        ]),
    )
}
