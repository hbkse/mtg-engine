use crate::ids::SINUOUS_VERMIN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sinuous Vermin: {3}{B}{B}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)
// As long as this creature is monstrous, it has menace. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SINUOUS_VERMIN,
        "Sinuous Vermin",
        "{1}{B}",
        &["Rat", "Horror"],
        2,
        2,
    )
    .with_ability(Ability::monstrosity(3, "{3}{B}{B}"))
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().monstrous(true),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Menace)),
        },
    ))
}
