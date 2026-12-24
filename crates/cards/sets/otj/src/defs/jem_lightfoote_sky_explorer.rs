use crate::helpers::*;
use crate::ids::JEM_LIGHTFOOTE_SKY_EXPLORER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Jem Lightfoote, Sky Explorer: Flying, vigilance
// At the beginning of your end step, if you haven't cast a spell from your hand this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JEM_LIGHTFOOTE_SKY_EXPLORER,
        "Jem Lightfoote, Sky Explorer",
        "{2}{W}{U}",
        &["Human", "Scout"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Flying, Vigilance])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            no_spell_from_hand_this_turn(),
            vec![],
            Effect::draw(1),
        )
        .with_text("At the beginning of your end step, if you haven't cast a spell from your hand this turn, draw a card."),
    )
}
