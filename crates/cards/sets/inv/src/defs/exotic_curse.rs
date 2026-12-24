use crate::helpers::*;
use crate::ids::EXOTIC_CURSE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Exotic Curse: Enchant creature
// Domain — Enchanted creature gets -1/-1 for each basic land type among lands you control.
pub fn card() -> CardDefinition {
    let minus = || Amount::Scaled(Box::new(domain()), -1);
    CardDefinition::aura(
        EXOTIC_CURSE,
        "Exotic Curse",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: minus(),
        toughness: minus(),
    }))
}
