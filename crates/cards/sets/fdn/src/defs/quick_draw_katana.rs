use crate::ids::QUICK_DRAW_KATANA;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Quick-Draw Katana: During your turn, equipped creature gets +2/+0 and has first strike. Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(QUICK_DRAW_KATANA, "Quick-Draw Katana", "{2}", "{2}")
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached(),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        ))
        .with_ability(Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached(),
                ability: Box::new(Ability::Keyword(FirstStrike)),
            },
        ))
}
