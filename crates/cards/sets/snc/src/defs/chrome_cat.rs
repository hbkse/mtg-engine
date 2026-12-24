use crate::ids::CHROME_CAT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Chrome Cat: When this creature enters, scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHROME_CAT, "Chrome Cat", "{3}", &["Cat"], 3, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_enters(Effect::scry(1)).with_text("When this creature enters, scry 1."),
        )
}
