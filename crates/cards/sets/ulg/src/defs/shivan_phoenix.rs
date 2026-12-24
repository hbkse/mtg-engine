use crate::ids::SHIVAN_PHOENIX;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Shivan Phoenix: Flying
// When this creature dies, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIVAN_PHOENIX,
        "Shivan Phoenix",
        "{4}{R}{R}",
        &["Phoenix"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("When this creature dies, return it to its owner's hand."),
    )
}
