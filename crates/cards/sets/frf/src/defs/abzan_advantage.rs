use crate::ids::ABZAN_ADVANTAGE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Abzan Advantage: Target player sacrifices an enchantment of their choice. Bolster 1. (Choose a creature with the least toughness among creatures you control and put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ABZAN_ADVANTAGE, "Abzan Advantage", "{1}{W}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::permanent().with_type(CardType::Enchantment),
                count: Amount::Fixed(1),
            },
            Effect::bolster(Amount::Fixed(1)),
        ]),
    )
}
