use crate::ids::MANA_CHAINS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Mana Chains: Enchant creature
// Enchanted creature has "Cumulative upkeep {1}." (At the beginning of its controller's upkeep, that player puts an age counter on it, then sacrifices it unless they pay its upkeep cost for each age counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(MANA_CHAINS, "Mana Chains", "{U}", ObjectFilter::creature()).with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::cumulative_upkeep("{1}")),
        }),
    )
}
