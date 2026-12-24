use crate::ids::HUNDRED_HANDED_ONE;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Hundred-Handed One: Vigilance
// {3}{W}{W}{W}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)
// As long as this creature is monstrous, it has reach and can block an additional ninety-nine creatures each combat.
pub fn card() -> CardDefinition {
    let monstrous = || Condition::Matches {
        what: Objects::This,
        filter: ObjectFilter::permanent().monstrous(true),
    };
    CardDefinition::creature(
        HUNDRED_HANDED_ONE,
        "Hundred-Handed One",
        "{2}{W}{W}",
        &["Giant"],
        3,
        5,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::monstrosity(3, "{3}{W}{W}{W}"))
    .with_ability(Ability::as_long_as(
        monstrous(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Reach)),
        },
    ))
    // Rule 509.1a's exception.
    .with_ability(Ability::as_long_as(
        monstrous(),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::block_additional(99),
        },
    ))
}
