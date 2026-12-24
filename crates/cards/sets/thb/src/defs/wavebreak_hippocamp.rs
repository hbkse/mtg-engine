use crate::helpers::*;
use crate::ids::WAVEBREAK_HIPPOCAMP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Wavebreak Hippocamp: Whenever you cast your first spell during each opponent's turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAVEBREAK_HIPPOCAMP,
        "Wavebreak Hippocamp",
        "{2}{U}",
        &["Horse", "Fish"],
        2,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(first_spell_on_opponents_turn(), vec![], Effect::draw(1)).with_text(
            "Whenever you cast your first spell during each opponent's turn, draw a card.",
        ),
    )
}
