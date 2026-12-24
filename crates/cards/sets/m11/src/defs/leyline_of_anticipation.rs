use crate::ids::LEYLINE_OF_ANTICIPATION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Leyline of Anticipation: If this card is in your opening hand, you may begin the game with it on the battlefield.
// You may cast spells as though they had flash.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        LEYLINE_OF_ANTICIPATION,
        "Leyline of Anticipation",
        "{2}{U}{U}",
    )
    .with_ability(Ability::Static(
        StaticAbility::may_begin_game_on_battlefield(),
    ))
    // Rules 609.4 / 609.4a: an "as though" permission.
    .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
        spells: ObjectFilter::spell(),
    }))
}
