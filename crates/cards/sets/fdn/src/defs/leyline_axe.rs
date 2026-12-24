use crate::ids::LEYLINE_AXE;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Leyline Axe: If this card is in your opening hand, you may begin the game with it on the battlefield. Equipped creature gets +1/+1 and has double strike and trample. Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(LEYLINE_AXE, "Leyline Axe", "{4}", "{3}")
        .with_ability(Ability::Static(
            StaticAbility::may_begin_game_on_battlefield(),
        ))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), DoubleStrike))
        .with_ability(Ability::grant(ObjectFilter::attached(), Trample))
}
