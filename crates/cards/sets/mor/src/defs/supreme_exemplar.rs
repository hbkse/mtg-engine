use crate::ids::SUPREME_EXEMPLAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Supreme Exemplar: Flying
// Champion an Elemental (When this enters, sacrifice it unless you exile another Elemental you control. When this leaves the battlefield, that card returns to the battlefield.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUPREME_EXEMPLAR,
        "Supreme Exemplar",
        "{6}{U}",
        &["Elemental"],
        10,
        10,
    )
    .with_keywords(&[Keyword::Flying])
    .champion(
        ObjectFilter::permanent().subtype("Elemental"),
        "an Elemental",
    )
}
