use crate::ids::TRANQUIL_DOMAIN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tranquil Domain: Destroy all non-Aura enchantments.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TRANQUIL_DOMAIN, "Tranquil Domain", "{1}{G}").spell(
        vec![],
        Effect::Destroy(Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Enchantment)
                .not_subtype("Aura"),
        )),
    )
}
