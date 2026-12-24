use crate::helpers::*;
use crate::ids::AKAWALLI_THE_SEETHING_TOWER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Akawalli, the Seething Tower: Descend 4 — As long as there are four or more permanent cards in your graveyard, Akawalli gets +2/+2 and has trample.
// Descend 8 — As long as there are eight or more permanent cards in your graveyard, Akawalli gets an additional +2/+2 and can't be blocked by more than one creature.
pub fn card() -> CardDefinition {
    let descend = |n: i32| Condition::AmountAtLeast {
        amount: count(permanent_card(FilterZone::Graveyard).you_control()),
        n,
    };
    CardDefinition::creature(
        AKAWALLI_THE_SEETHING_TOWER,
        "Akawalli, the Seething Tower",
        "{1}{B}{G}",
        &["Fungus"],
        3,
        3,
    )
    .legendary()
    .with_ability(self_static(
        descend(4),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
    .with_ability(self_static(
        descend(4),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Trample)),
        },
    ))
    .with_ability(self_static(
        descend(8),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
        },
    ))
    .with_ability(self_static(
        descend(8),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::MaxBlockers(1),
        },
    ))
}
