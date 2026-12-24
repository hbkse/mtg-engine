use crate::ids::ESSENCE_FILTER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Essence Filter: Destroy all enchantments or all nonwhite enchantments.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ESSENCE_FILTER, "Essence Filter", "{1}{G}{G}").spell(
        // Rule 608.2d: not modal, chosen as it resolves.
        vec![],
        Effect::ChoiceOf(vec![
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )),
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .not_color(Color::White),
            )),
        ]),
    )
}
