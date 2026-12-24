use crate::ids::AVATAR_OF_HOPE;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Avatar of Hope: If you have 3 or less life, this spell costs {6} less to cast.
// Flying
// This creature can block any number of creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVATAR_OF_HOPE,
        "Avatar of Hope",
        "{6}{W}{W}",
        &["Avatar"],
        4,
        9,
    )
    .with_ability(Ability::CostsLess {
        amount: 6,
        per: None,
        condition: Some(Condition::Not(Box::new(Condition::AmountAtLeast {
            amount: Amount::LifeOf(PlayerRef::Controller),
            n: 4,
        }))),
    })
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::BlockAnyNumber,
    }))
}
