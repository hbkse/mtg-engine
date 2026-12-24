use crate::ids::SPORE_CRAWLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Spore Crawler: When this creature dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPORE_CRAWLER, "Spore Crawler", "{2}{G}", &["Fungus"], 3, 2)
        .with_ability(
            Ability::when_dies(Effect::draw(1)).with_text("When this creature dies, draw a card."),
        )
}
