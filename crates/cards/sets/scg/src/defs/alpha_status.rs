use crate::helpers::*;
use crate::ids::ALPHA_STATUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Alpha Status: Enchant creature
// Enchanted creature gets +2/+2 for each other creature on the battlefield that shares a creature type with it.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ALPHA_STATUS,
        "Alpha Status",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: bonus(),
        toughness: bonus(),
    }))
}

/// 2 for each other creature that shares a creature type with the enchanted
/// one.
fn bonus() -> Amount {
    Amount::Scaled(
        Box::new(count(
            ObjectFilter::creature()
                .except(ObjectFilter::attached())
                .shares(SharedQuality::CreatureType, ObjectFilter::attached()),
        )),
        2,
    )
}
