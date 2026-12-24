use crate::ids::BRAID_OF_FIRE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Braid of Fire: Cumulative upkeep—Add {R}. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BRAID_OF_FIRE, "Braid of Fire", "{1}{R}").with_ability(
        Ability::cumulative_upkeep_with(
            ResolutionCost::Perform {
                effect: Box::new(Effect::add_mana(mtg_engine_core::mana::ManaType::Red)),
                payable: None,
            },
            "Cumulative upkeep—Add {R}.",
        ),
    )
}
