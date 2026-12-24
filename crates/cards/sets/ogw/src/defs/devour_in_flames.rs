use crate::helpers::*;
use crate::ids::DEVOUR_IN_FLAMES;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Devour in Flames: As an additional cost to cast this spell, return a land you control to its owner's hand.
// Devour in Flames deals 5 damage to target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEVOUR_IN_FLAMES, "Devour in Flames", "{2}{R}")
        .with_ability(Ability::AdditionalCost(Cost::return_permanent(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )))
        .spell(
            vec![TargetSpec::object(creature_or_planeswalker())],
            Effect::damage(5, 0),
        )
}
