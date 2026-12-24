use crate::helpers::*;
use crate::ids::FIRES_OF_INVENTION;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Fires of Invention: You can cast spells only during your turn and you can cast no more than two spells each turn.
// You may cast spells with mana value less than or equal to the number of lands you control without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FIRES_OF_INVENTION, "Fires of Invention", "{3}{R}")
        .with_ability(Ability::as_long_as(
            Condition::Not(Box::new(Condition::YourTurn)),
            StaticAbility::CantCast {
                spells: ObjectFilter::spell(),
                casters: Who::You,
            },
        ))
        .with_ability(Ability::Static(StaticAbility::CantCast {
            spells: ObjectFilter::spell().nth_or_later_spell_this_turn(3),
            casters: Who::You,
        }))
        .with_ability(Ability::Static(
            StaticAbility::cast_without_paying_mana_cost(
                ObjectFilter::spell().max_mana_value_amount(count(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                )),
                Who::You,
            ),
        ))
}
