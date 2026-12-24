use crate::ids::BENEVOLENT_RIVER_SPIRIT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Benevolent River Spirit: As an additional cost to cast this spell, waterbend {5}. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
// Flying, ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// When this creature enters, scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BENEVOLENT_RIVER_SPIRIT,
        "Benevolent River Spirit",
        "{U}{U}",
        &["Spirit"],
        4,
        5,
    )
    .with_ability(Ability::AdditionalCost(Cost::waterbend("{5}")))
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::when_enters(Effect::scry(2)).with_text("When this creature enters, scry 2."),
    )
}
