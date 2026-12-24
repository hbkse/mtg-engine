use crate::helpers::*;
use crate::ids::RADIANT_DESTINY;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;

// Radiant Destiny: Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// As this enchantment enters, choose a creature type.
// Creatures you control of the chosen type get +1/+1. As long as you have the city's blessing, they also have vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RADIANT_DESTINY, "Radiant Destiny", "{2}{W}")
        .with_ability(Ability::ascend())
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::anthem(creatures_you_control().chosen_type(), 1, 1))
        .with_ability(Ability::as_long_as(
            Condition::citys_blessing(),
            StaticAbility::GrantAbility {
                filter: creatures_you_control().chosen_type(),
                ability: Box::new(Ability::Keyword(Keyword::Vigilance)),
            },
        ))
}
