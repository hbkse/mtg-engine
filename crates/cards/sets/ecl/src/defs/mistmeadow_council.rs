use crate::helpers::*;
use crate::ids::MISTMEADOW_COUNCIL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Mistmeadow Council: This spell costs {1} less to cast if you control a Kithkin.
// When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTMEADOW_COUNCIL,
        "Mistmeadow Council",
        "{4}{G}",
        &["Kithkin", "Advisor"],
        4,
        3,
    )
    // Rule 601.2f: a cost reduction.
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: None,
        condition: Some(you_control_one(
            ObjectFilter::permanent().subtype("Kithkin").you_control(),
        )),
    })
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
}
