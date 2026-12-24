use crate::helpers::*;
use crate::ids::ARCANIS_THE_OMNIPOTENT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Arcanis the Omnipotent: {T}: Draw three cards. {2}{U}{U}: Return Arcanis to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCANIS_THE_OMNIPOTENT,
        "Arcanis the Omnipotent",
        "{3}{U}{U}{U}",
        &["Wizard"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], Effect::draw(3))
            .with_text("{T}: Draw three cards."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}{U}")],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{2}{U}{U}: Return Arcanis to its owner's hand."),
    )
}
