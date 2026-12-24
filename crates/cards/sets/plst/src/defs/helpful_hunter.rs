use crate::ids::HELPFUL_HUNTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Helpful Hunter: When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HELPFUL_HUNTER, "Helpful Hunter", "{1}{W}", &["Cat"], 1, 1)
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this creature enters, draw a card."),
        )
}
