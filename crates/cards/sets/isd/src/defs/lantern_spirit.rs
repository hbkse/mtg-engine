use crate::helpers::*;
use crate::ids::LANTERN_SPIRIT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Lantern Spirit: Flying
// {U}: Return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LANTERN_SPIRIT,
        "Lantern Spirit",
        "{2}{U}",
        &["Spirit"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{U}: Return this creature to its owner's hand."),
    )
}
