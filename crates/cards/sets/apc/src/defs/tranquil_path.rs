use crate::ids::TRANQUIL_PATH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tranquil Path: Destroy all enchantments.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRANQUIL_PATH, "Tranquil Path", "{4}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )),
            Effect::draw(1),
        ]),
    )
}
