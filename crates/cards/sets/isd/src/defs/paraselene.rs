use crate::ids::PARASELENE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Paraselene: Destroy all enchantments. You gain 1 life for each enchantment destroyed this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PARASELENE, "Paraselene", "{2}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            ))
            .named("destroyed"),
            // Rule 608.2c: one life for each enchantment destroyed.
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: mtg_engine_core::effect::Amount::named("destroyed"),
            },
        ]),
    )
}
