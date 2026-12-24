use crate::ids::TRANQUILITY;
use mtg_engine_core::card::{CardDefinition, CardType::Enchantment};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tranquility: Destroy all enchantments.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRANQUILITY, "Tranquility", "{2}{G}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent().with_type(Enchantment),
        )),
    )
}
