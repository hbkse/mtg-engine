use crate::ids::GLACIAL_PLATING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Glacial Plating: Enchant creature
// Cumulative upkeep {S} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it. {S} can be paid with one mana from a snow source.)
// Enchanted creature gets +3/+3 for each age counter on this Aura.
pub fn card() -> CardDefinition {
    let three_each = || Amount::Scaled(Box::new(Amount::age_counters()), 3);
    CardDefinition::aura(
        GLACIAL_PLATING,
        "Glacial Plating",
        "{2}{W}{W}",
        ObjectFilter::creature(),
    )
    .with_supertype(Supertype::Snow)
    .with_ability(Ability::cumulative_upkeep("{S}"))
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: three_each(),
        toughness: three_each(),
    }))
}
