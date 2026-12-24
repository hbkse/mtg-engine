use crate::ids::MIRE_IN_MISERY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mire in Misery: Each opponent sacrifices a creature or enchantment of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIRE_IN_MISERY, "Mire in Misery", "{1}{B}").spell(
        vec![],
        Effect::PlayerSacrifices {
            player: PlayerRef::EachOpponent,
            filter: ObjectFilter::permanent()
                .any_type(&[CardType::Creature, CardType::Enchantment]),
            count: Amount::Fixed(1),
        },
    )
}
