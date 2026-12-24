use crate::helpers::*;
use crate::ids::TONBERRY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Tonberry: This creature enters tapped with a stun counter on it. (If it would become untapped, remove a stun counter from it instead.)
// Chef's Knife — During your turn, this creature has first strike and deathtouch.
pub fn card() -> CardDefinition {
    let during_your_turn = |keyword: Keyword| {
        self_static(
            Condition::YourTurn,
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(keyword)),
            },
        )
    };
    CardDefinition::creature(TONBERRY, "Tonberry", "{B}", &["Salamander", "Horror"], 2, 1)
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: stun(),
            count: Amount::Fixed(1),
            condition: None,
        }))
        .with_ability(during_your_turn(Keyword::FirstStrike))
        .with_ability(during_your_turn(Keyword::Deathtouch))
}
