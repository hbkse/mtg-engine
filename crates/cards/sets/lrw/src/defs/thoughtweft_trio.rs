use crate::ids::THOUGHTWEFT_TRIO;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Thoughtweft Trio: First strike, vigilance
// Champion a Kithkin (When this enters, sacrifice it unless you exile another Kithkin you control. When this leaves the battlefield, that card returns to the battlefield.)
// This creature can block any number of creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOUGHTWEFT_TRIO,
        "Thoughtweft Trio",
        "{2}{W}{W}",
        &["Kithkin", "Soldier"],
        5,
        5,
    )
    .with_keywords(&[Keyword::FirstStrike, Keyword::Vigilance])
    .champion(ObjectFilter::permanent().subtype("Kithkin"), "a Kithkin")
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::BlockAnyNumber,
    }))
}
