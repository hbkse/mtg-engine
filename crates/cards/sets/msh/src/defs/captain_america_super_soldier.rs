use crate::ids::CAPTAIN_AMERICA_SUPER_SOLDIER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Captain America, Super-Soldier: First strike
// Captain America enters with a shield counter on him. (If he would be dealt damage or destroyed, remove a shield counter from him instead.)
// As long as Captain America has a shield counter on him, you and other Heroes you control have hexproof.
pub fn card() -> CardDefinition {
    {
        let shielded = || Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().with_counter(CounterKind::shield()),
        };
        CardDefinition::creature(
            CAPTAIN_AMERICA_SUPER_SOLDIER,
            "Captain America, Super-Soldier",
            "{1}{W}{W}",
            &["Human", "Soldier", "Hero"],
            3,
            2,
        )
        .legendary()
        .with_keywords(&[Keyword::FirstStrike])
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::shield(),
            count: Amount::Fixed(1),
            condition: None,
        }))
        .with_ability(Ability::as_long_as(
            shielded(),
            StaticAbility::you_have(Ability::Keyword(Keyword::Hexproof)),
        ))
        .with_ability(Ability::as_long_as(
            shielded(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::creature()
                    .subtype("Hero")
                    .you_control()
                    .other(),
                ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
            },
        ))
    }
}
