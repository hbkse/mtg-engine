use crate::ids::DAWNING_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dawning Angel: Flying
// When this creature enters, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DAWNING_ANGEL, "Dawning Angel", "{4}{W}", &["Angel"], 3, 2)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::when_enters(Effect::gain_life(4))
                .with_text("When this creature enters, you gain 4 life."),
        )
}
