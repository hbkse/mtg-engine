use crate::helpers::*;
use crate::ids::CRAB_UMBRA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Crab Umbra: Enchant creature
// {2}{U}: Untap enchanted creature.
// Umbra armor (If enchanted creature would be destroyed, instead remove all damage from it and destroy this Aura.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(CRAB_UMBRA, "Crab Umbra", "{U}", ObjectFilter::creature())
        .with_ability(
            Ability::activated(
                vec![mana("{2}{U}")],
                vec![],
                Effect::Untap(Objects::Attached),
            )
            .with_text("{2}{U}: Untap enchanted creature."),
        )
        .with_ability(Ability::umbra_armor())
}
