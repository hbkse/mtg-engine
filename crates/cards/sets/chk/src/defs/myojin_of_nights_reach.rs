use crate::helpers::*;
use crate::ids::MYOJIN_OF_NIGHTS_REACH;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Myojin of Night's Reach: Myojin of Night's Reach enters with a divinity counter on it if you cast it from your hand. Myojin of Night's Reach has indestructible as long as it has a divinity counter on it. Remove a divinity counter from Myojin of Night's Reach: Each opponent discards their hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MYOJIN_OF_NIGHTS_REACH,
        "Myojin of Night's Reach",
        "{5}{B}{B}{B}",
        &["Spirit"],
        5,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: named("divinity"),
        count: Amount::Fixed(1),
        condition: Some(Condition::CastFromHand),
    }))
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(named("divinity")),
            },
            n: 1,
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Indestructible)),
        },
    ))
    .with_ability(Ability::activated(
        vec![Cost::RemoveCounters {
            counter: named("divinity"),
            count: 1,
        }],
        vec![],
        Effect::Discard {
            player: PlayerRef::EachOpponent,
            count: None,
        },
    ).with_text("Remove a divinity counter from Myojin of Night's Reach: Each opponent discards their hand."))
}
