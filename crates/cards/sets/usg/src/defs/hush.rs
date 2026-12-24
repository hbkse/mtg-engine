use crate::ids::HUSH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Hush: Destroy all enchantments.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HUSH, "Hush", "{3}{G}")
        .with_ability(Ability::cycling("{2}"))
        .spell(
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )),
        )
}
