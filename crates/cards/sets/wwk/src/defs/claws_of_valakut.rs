use crate::helpers::*;
use crate::ids::CLAWS_OF_VALAKUT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Claws of Valakut: Enchant creature
// Enchanted creature gets +1/+0 for each Mountain you control and has first strike.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CLAWS_OF_VALAKUT,
        "Claws of Valakut",
        "{1}{R}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: count(ObjectFilter::permanent().subtype("Mountain").you_control()),
        toughness: Amount::Fixed(0),
    }))
    .with_ability(Ability::grant(
        ObjectFilter::attached(),
        Keyword::FirstStrike,
    ))
}
