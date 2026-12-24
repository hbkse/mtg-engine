use crate::helpers::*;
use crate::ids::TRANQUIL_GROVE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::Enchantment};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tranquil Grove: {1}{G}{G}: Destroy all other enchantments.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TRANQUIL_GROVE, "Tranquil Grove", "{1}{G}").with_ability(
        Ability::activated(
            vec![mana("{1}{G}{G}")],
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent().with_type(Enchantment).other(),
            )),
        )
        .with_text("{1}{G}{G}: Destroy all other enchantments."),
    )
}
