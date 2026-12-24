use crate::helpers::*;
use crate::ids::SYLVAN_YETI;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Sylvan Yeti: Sylvan Yeti's power is equal to the number of cards in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SYLVAN_YETI, "Sylvan Yeti", "{2}{G}{G}", &["Yeti"], 0, 4)
        .star_pt(true, false)
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: cards_in_your_hand(),
                toughness: Amount::Fixed(4),
            },
        ))
}
