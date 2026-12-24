use crate::ids::WILLOW_WIND;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Willow-Wind: Flying
// When this creature enters, scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WILLOW_WIND, "Willow-Wind", "{4}{U}", &["Elemental"], 3, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![], Effect::scry(2))
                .with_text("When this creature enters, scry 2."),
        )
}
