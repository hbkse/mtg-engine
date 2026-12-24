use crate::ids::BACK_TO_NATURE;
use mtg_engine_core::card::{CardDefinition, CardType::Enchantment};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Back to Nature: Destroy all enchantments.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BACK_TO_NATURE, "Back to Nature", "{1}{G}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent().with_type(Enchantment),
        )),
    )
}
