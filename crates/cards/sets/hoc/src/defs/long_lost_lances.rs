use crate::helpers::*;
use crate::ids::LONG_LOST_LANCES;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Long-Lost Lances: Equipped creature gets +2/+0.
// During your turn, creatures you control that are equipped have first strike and vigilance.
// Equip {2}
pub fn card() -> CardDefinition {
    let on_your_turn = |keyword| {
        Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::GrantAbility {
                filter: creatures_you_control().equipped(true),
                ability: Box::new(Ability::Keyword(keyword)),
            },
        )
    };
    CardDefinition::equipment(LONG_LOST_LANCES, "Long-Lost Lances", "{2}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(on_your_turn(Keyword::FirstStrike))
        .with_ability(on_your_turn(Keyword::Vigilance))
}
