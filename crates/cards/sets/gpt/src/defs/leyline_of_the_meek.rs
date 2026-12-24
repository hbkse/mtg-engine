use crate::ids::LEYLINE_OF_THE_MEEK;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Leyline of the Meek: If this card is in your opening hand, you may begin the game with it on the battlefield.
// Creature tokens get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LEYLINE_OF_THE_MEEK, "Leyline of the Meek", "{2}{W}{W}")
        .with_ability(Ability::Static(
            StaticAbility::may_begin_game_on_battlefield(),
        ))
        .with_ability(Ability::anthem(ObjectFilter::creature().token(true), 1, 1))
}
