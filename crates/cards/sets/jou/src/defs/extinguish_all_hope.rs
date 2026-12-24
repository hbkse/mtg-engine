use crate::ids::EXTINGUISH_ALL_HOPE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Extinguish All Hope: Destroy all nonenchantment creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXTINGUISH_ALL_HOPE, "Extinguish All Hope", "{4}{B}{B}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::creature().not_type(CardType::Enchantment),
        )),
    )
}
