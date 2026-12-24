use crate::helpers::*;
use crate::ids::AURAMANCERS_GUISE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Auramancer's Guise: Enchant creature
// Enchanted creature gets +2/+2 for each Aura attached to it and has vigilance.
pub fn card() -> CardDefinition {
    let auras = || {
        Amount::Scaled(
            Box::new(count(
                ObjectFilter::permanent()
                    .subtype("Aura")
                    .attached_to_same_object(),
            )),
            2,
        )
    };
    CardDefinition::aura(
        AURAMANCERS_GUISE,
        "Auramancer's Guise",
        "{2}{U}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: auras(),
        toughness: auras(),
    }))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
}
