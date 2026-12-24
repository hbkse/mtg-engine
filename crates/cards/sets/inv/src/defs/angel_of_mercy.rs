use crate::ids::ANGEL_OF_MERCY;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Angel of Mercy: Flying
// When this creature enters, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANGEL_OF_MERCY, "Angel of Mercy", "{4}{W}", &["Angel"], 3, 3)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::when_enters(Effect::gain_life(3))
                .with_text("When this creature enters, you gain 3 life."),
        )
}
