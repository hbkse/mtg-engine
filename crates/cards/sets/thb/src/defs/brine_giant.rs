use crate::ids::BRINE_GIANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Brine Giant: Affinity for enchantments (This spell costs {1} less to cast for each enchantment you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRINE_GIANT, "Brine Giant", "{6}{U}", &["Giant"], 5, 6).with_ability(
        Ability::Affinity(
            ObjectFilter::permanent()
                .with_type(CardType::Enchantment)
                .you_control(),
        ),
    )
}
