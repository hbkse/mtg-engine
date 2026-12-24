use crate::ids::LEYLINE_OF_PUNISHMENT;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// Leyline of Punishment: If this card is in your opening hand, you may begin the game with it on the battlefield.
// Players can't gain life.
// Damage can't be prevented.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LEYLINE_OF_PUNISHMENT, "Leyline of Punishment", "{2}{R}{R}")
        .with_ability(Ability::Static(
            StaticAbility::may_begin_game_on_battlefield(),
        ))
        // Rule 119.7.
        .with_ability(Ability::Static(StaticAbility::cant_gain_life(Who::Any)))
        // Rule 615.12.
        .with_ability(Ability::Static(StaticAbility::damage_cant_be_prevented()))
}
