use crate::ids::LONG_LAKE_NUISANCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Long Lake Nuisance: Flying
// When this creature enters, recruit. (Draw a card, then discard a card. If you discarded a nonland card, create a 1/1 white Human Soldier creature token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LONG_LAKE_NUISANCE,
        "Long Lake Nuisance",
        "{3}{U}",
        &["Bird"],
        3,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::recruit()).with_text("When this creature enters, recruit."),
    )
}
