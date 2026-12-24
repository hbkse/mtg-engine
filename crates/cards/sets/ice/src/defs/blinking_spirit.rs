use crate::helpers::*;
use crate::ids::BLINKING_SPIRIT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Blinking Spirit: {0}: Return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLINKING_SPIRIT,
        "Blinking Spirit",
        "{3}{W}",
        &["Spirit"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{0}")],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{0}: Return this creature to its owner's hand."),
    )
}
