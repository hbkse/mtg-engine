use crate::ids::TEMPEST_OF_LIGHT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tempest of Light: Destroy all enchantments.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TEMPEST_OF_LIGHT, "Tempest of Light", "{2}{W}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent().with_type(CardType::Enchantment),
        )),
    )
}
