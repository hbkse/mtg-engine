use crate::ids::ELENDA_SAINT_OF_DUSK;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Elenda, Saint of Dusk: Lifelink, hexproof from instants. As long as your life total is greater than your starting life total, Elenda gets +1/+1 and has menace. Elenda gets an additional +5/+5 as long as your life total is at least 10 greater than your starting life total.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELENDA_SAINT_OF_DUSK,
        "Elenda, Saint of Dusk",
        "{2}{W}{B}",
        &["Vampire", "Knight"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Lifelink])
    .with_ability(Ability::HexproofFrom(
        ObjectFilter::in_zone(FilterZone::Any).with_type(Instant),
    ))
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::Minus(
                Box::new(Amount::LifeOf(PlayerRef::Controller)),
                Box::new(Amount::StartingLife),
            ),
            n: 1,
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::Minus(
                Box::new(Amount::LifeOf(PlayerRef::Controller)),
                Box::new(Amount::StartingLife),
            ),
            n: 1,
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Menace)),
        },
    ))
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::Minus(
                Box::new(Amount::LifeOf(PlayerRef::Controller)),
                Box::new(Amount::StartingLife),
            ),
            n: 10,
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(5),
            toughness: Amount::Fixed(5),
        },
    ))
}
