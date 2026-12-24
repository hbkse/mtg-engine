use crate::ids::OWLBEAR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Owlbear: Trample
// Keen Senses — When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OWLBEAR, "Owlbear", "{3}{G}{G}", &["Bird", "Bear"], 4, 4)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("Keen Senses — When this creature enters, draw a card."),
        )
}
