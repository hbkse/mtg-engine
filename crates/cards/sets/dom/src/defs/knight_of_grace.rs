use crate::ids::KNIGHT_OF_GRACE;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Knight of Grace: First strike. Hexproof from black. This creature gets +1/+0 as long as any player controls a black permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_GRACE,
        "Knight of Grace",
        "{1}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_keywords(&[FirstStrike])
    .with_ability(Ability::HexproofFrom(
        ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any).color(Color::Black),
    ))
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::Aggregate {
                over: Objects::Matching(ObjectFilter::permanent().color(Color::Black)),
                what: Aggregate::Count,
            },
            n: 1,
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
}
