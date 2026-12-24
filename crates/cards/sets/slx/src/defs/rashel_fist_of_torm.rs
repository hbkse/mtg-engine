use crate::helpers::*;
use crate::ids::RASHEL_FIST_OF_TORM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rashel, Fist of Torm: Double strike
// Auras you control have exalted. (Whenever a creature you control attacks alone, it gets +1/+1 until end of turn for each instance of exalted among permanents you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RASHEL_FIST_OF_TORM,
        "Rashel, Fist of Torm",
        "{2}{W}{W}",
        &["Human", "Knight"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().subtype("Aura").you_control(),
        ability: Box::new(Ability::exalted()),
    }))
}
