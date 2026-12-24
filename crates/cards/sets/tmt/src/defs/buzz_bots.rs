use crate::ids::BUZZ_BOTS;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Buzz Bots: Flying, vigilance
// When this creature dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BUZZ_BOTS, "Buzz Bots", "{1}{U}", &["Robot", "Insect"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Flying, Vigilance])
        .with_ability(
            Ability::triggered(Trigger::this_dies(), vec![], Effect::draw(1))
                .with_text("When this creature dies, draw a card."),
        )
}
