use crate::helpers::*;
use crate::ids::VANISHING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Vanishing: Enchant creature
// {U}{U}: Enchanted creature phases out. (While it's phased out, it's treated as though it doesn't exist. It phases in before its controller untaps during their next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(VANISHING, "Vanishing", "{U}", ObjectFilter::creature()).with_ability(
        Ability::activated(
            vec![mana("{U}{U}")],
            vec![],
            Effect::phase_out(Objects::Attached),
        )
        .with_text("{U}{U}: Enchanted creature phases out."),
    )
}
