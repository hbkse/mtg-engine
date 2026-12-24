use crate::helpers::*;
use crate::ids::THUNDERFOOT_BALOTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Thunderfoot Baloth: Trample
// Lieutenant — As long as you control your commander, this creature gets +2/+2 and other creatures you control get +2/+2 and have trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDERFOOT_BALOTH,
        "Thunderfoot Baloth",
        "{4}{G}{G}",
        &["Beast"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(lieutenant(Ability::anthem(
        ObjectFilter::attached_self(),
        2,
        2,
    )))
    .with_ability(lieutenant(Ability::anthem(
        creatures_you_control().other(),
        2,
        2,
    )))
    .with_ability(lieutenant(Ability::grant(
        creatures_you_control().other(),
        Keyword::Trample,
    )))
}
