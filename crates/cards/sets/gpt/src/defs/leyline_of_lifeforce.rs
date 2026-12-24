use crate::ids::LEYLINE_OF_LIFEFORCE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Leyline of Lifeforce: If this card is in your opening hand, you may begin the game with it on the battlefield.
// Creature spells can't be countered.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LEYLINE_OF_LIFEFORCE, "Leyline of Lifeforce", "{2}{G}{G}")
        .with_ability(Ability::Static(
            StaticAbility::may_begin_game_on_battlefield(),
        ))
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().with_type(CardType::Creature),
        )))
}
