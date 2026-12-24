use crate::ids::SIMPLIFY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Simplify: Each player sacrifices an enchantment of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SIMPLIFY, "Simplify", "{G}").spell(
        vec![],
        Effect::PlayerSacrifices {
            player: PlayerRef::EachPlayer,
            filter: ObjectFilter::permanent().with_type(CardType::Enchantment),
            count: Amount::Fixed(1),
        },
    )
}
