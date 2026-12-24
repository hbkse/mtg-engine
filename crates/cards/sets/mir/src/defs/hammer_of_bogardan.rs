use crate::helpers::*;
use crate::ids::HAMMER_OF_BOGARDAN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Hammer of Bogardan: Hammer of Bogardan deals 3 damage to any target.
// {2}{R}{R}{R}: Return this card from your graveyard to your hand. Activate only during your upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HAMMER_OF_BOGARDAN, "Hammer of Bogardan", "{1}{R}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0))
        // Rule 113.6: the ability works from the graveyard.
        .with_ability(graveyard_ability(
            vec![mana("{2}{R}{R}{R}")],
            Effect::ReturnToHand(Objects::This),
            Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::DuringStep(Step::Upkeep),
            ])),
            "{2}{R}{R}{R}: Return this card from your graveyard to your hand. Activate only during your upkeep.",
        ))
}
