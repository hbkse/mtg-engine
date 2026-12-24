use crate::helpers::*;
use crate::ids::MILITANT_INQUISITOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Militant Inquisitor: This creature gets +1/+0 for each Equipment you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MILITANT_INQUISITOR,
        "Militant Inquisitor",
        "{2}{W}",
        &["Human", "Cleric"],
        2,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: count(ObjectFilter::permanent().subtype("Equipment").you_control()),
        toughness: Amount::Fixed(0),
    }))
}
