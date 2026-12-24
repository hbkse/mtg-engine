use crate::helpers::*;
use crate::ids::WOODBORN_BEHEMOTH;
use mtg_engine_core::ability::{Ability, Keyword::Trample, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Woodborn Behemoth: As long as you control eight or more lands, this creature gets +4/+4 and has trample. (It can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    let eight_lands = || control_at_least(ObjectFilter::permanent().with_type(CardType::Land), 8);
    CardDefinition::creature(
        WOODBORN_BEHEMOTH,
        "Woodborn Behemoth",
        "{3}{G}{G}",
        &["Elemental"],
        4,
        4,
    )
    .with_ability(self_static(
        eight_lands(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(4),
            toughness: Amount::Fixed(4),
        },
    ))
    .with_ability(self_static(
        eight_lands(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Trample)),
        },
    ))
}
