use crate::helpers::*;
use crate::ids::GUTTERBONES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Gutterbones: This creature enters tapped.
// {1}{B}: Return this card from your graveyard to your hand. Activate only during your turn and only if an opponent lost life this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GUTTERBONES, "Gutterbones", "{B}", &["Skeleton", "Warrior"], 2, 1)
        .with_ability(Ability::enters_tapped())
        .with_ability(graveyard_ability(
            vec![mana("{1}{B}")],
            Effect::ReturnToHand(Objects::This),
            Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::opponent_lost_life_this_turn(),
            ])),
            "{1}{B}: Return this card from your graveyard to your hand. Activate only during your turn and only if an opponent lost life this turn.",
        ))
}
