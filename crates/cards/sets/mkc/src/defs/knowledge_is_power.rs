use crate::helpers::*;
use crate::ids::KNOWLEDGE_IS_POWER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Knowledge Is Power: Creatures you control get +X/+X, where X is the number of cards you've drawn this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(KNOWLEDGE_IS_POWER, "Knowledge Is Power", "{3}{W}{U}").with_ability(
        Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control(),
            power: Amount::cards_drawn_this_turn(),
            toughness: Amount::cards_drawn_this_turn(),
        }),
    )
}
