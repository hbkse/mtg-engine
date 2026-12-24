use crate::ids::NOVA_CHASER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Nova Chaser: Trample
// Champion an Elemental (When this enters, sacrifice it unless you exile another Elemental you control. When this leaves the battlefield, that card returns to the battlefield.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOVA_CHASER,
        "Nova Chaser",
        "{3}{R}",
        &["Elemental", "Warrior"],
        10,
        2,
    )
    .with_keywords(&[Keyword::Trample])
    .champion(
        ObjectFilter::permanent().subtype("Elemental"),
        "an Elemental",
    )
}
