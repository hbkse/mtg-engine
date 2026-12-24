use crate::ids::WEATHERSEED_TREEFOLK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Weatherseed Treefolk: Trample
// When this creature dies, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEATHERSEED_TREEFOLK,
        "Weatherseed Treefolk",
        "{2}{G}{G}{G}",
        &["Treefolk"],
        5,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("When this creature dies, return it to its owner's hand."),
    )
}
