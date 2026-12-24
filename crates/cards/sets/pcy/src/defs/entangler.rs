use crate::ids::ENTANGLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Entangler: Enchant creature
// Enchanted creature can block any number of creatures.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ENTANGLER,
        "Entangler",
        "{2}{W}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::BlockAnyNumber,
    }))
}
