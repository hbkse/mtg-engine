use crate::helpers::cost;
use crate::ids::FLEETING_IMAGE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Fleeting Image: Flying (This creature can't be blocked except by creatures with flying or reach.)
// {1}{U}: Return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLEETING_IMAGE,
        "Fleeting Image",
        "{2}{U}",
        &["Illusion"],
        2,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{1}{U}"))],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{1}{U}: Return this creature to its owner's hand."),
    )
}
