use crate::helpers::*;
use crate::ids::LOYAL_GRYFF;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flash, Flying},
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Loyal Gryff: Flash
// Flying
// When this creature enters, you may return another creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOYAL_GRYFF,
        "Loyal Gryff",
        "{2}{W}",
        &["Hippogriff"],
        2,
        2,
    )
    .with_keywords(&[Flash, Flying])
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::seq(vec![
                Effect::choose_objects(PlayerRef::Controller, creatures_you_control().other(), 1).named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ])),
        })
        .with_text("When this creature enters, you may return another creature you control to its owner's hand."),
    )
}
