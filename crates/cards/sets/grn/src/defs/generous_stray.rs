use crate::ids::GENEROUS_STRAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Generous Stray: When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GENEROUS_STRAY, "Generous Stray", "{2}{G}", &["Cat"], 1, 2)
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this creature enters, draw a card."),
        )
}
