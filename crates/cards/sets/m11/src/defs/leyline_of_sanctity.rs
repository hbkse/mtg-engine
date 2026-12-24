use crate::ids::LEYLINE_OF_SANCTITY;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Leyline of Sanctity: If this card is in your opening hand, you may begin the game with it on the battlefield.
// You have hexproof. (You can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LEYLINE_OF_SANCTITY, "Leyline of Sanctity", "{2}{W}{W}")
        .with_ability(Ability::Static(
            StaticAbility::may_begin_game_on_battlefield(),
        ))
        .with_ability(Ability::Static(StaticAbility::you_have(Ability::Keyword(
            Hexproof,
        ))))
}
