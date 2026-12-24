use crate::helpers::*;
use crate::ids::QUAG_SICKNESS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Quag Sickness: Enchant creature
// Enchanted creature gets -1/-1 for each Swamp you control.
pub fn card() -> CardDefinition {
    let minus = || {
        Amount::Scaled(
            Box::new(count(
                ObjectFilter::permanent().subtype("Swamp").you_control(),
            )),
            -1,
        )
    };
    CardDefinition::aura(
        QUAG_SICKNESS,
        "Quag Sickness",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: minus(),
        toughness: minus(),
    }))
}
