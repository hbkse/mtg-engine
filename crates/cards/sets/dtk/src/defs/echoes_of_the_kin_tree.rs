use crate::helpers::*;
use crate::ids::ECHOES_OF_THE_KIN_TREE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Echoes of the Kin Tree: {2}{W}: Bolster 1. (Choose a creature with the least toughness among creatures you control and put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ECHOES_OF_THE_KIN_TREE, "Echoes of the Kin Tree", "{1}{W}")
        .with_ability(
            Ability::activated(
                vec![mana("{2}{W}")],
                vec![],
                Effect::bolster(Amount::Fixed(1)),
            )
            .with_text("{2}{W}: Bolster 1."),
        )
}
