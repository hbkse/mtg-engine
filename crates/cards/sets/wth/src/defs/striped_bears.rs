use crate::ids::STRIPED_BEARS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Striped Bears: When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STRIPED_BEARS, "Striped Bears", "{3}{G}", &["Bear"], 2, 2)
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this creature enters, draw a card."),
        )
}
