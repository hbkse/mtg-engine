use crate::helpers::*;
use crate::ids::ANGELIC_FIELD_MARSHAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Angelic Field Marshal: Flying
// Lieutenant — As long as you control your commander, this creature gets +2/+2 and creatures you control have vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANGELIC_FIELD_MARSHAL,
        "Angelic Field Marshal",
        "{2}{W}{W}",
        &["Angel"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(lieutenant(Ability::anthem(
        ObjectFilter::attached_self(),
        2,
        2,
    )))
    .with_ability(lieutenant(Ability::grant(
        creatures_you_control(),
        Keyword::Vigilance,
    )))
}
