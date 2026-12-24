use crate::ids::SKITTERING_CRUSTACEAN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Skittering Crustacean: {6}{U}: Monstrosity 4. (If this creature isn't monstrous, put four +1/+1 counters on it and it becomes monstrous.)
// As long as this creature is monstrous, it has hexproof. (It can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKITTERING_CRUSTACEAN,
        "Skittering Crustacean",
        "{2}{U}",
        &["Crab"],
        2,
        3,
    )
    .with_ability(Ability::monstrosity(4, "{6}{U}"))
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().monstrous(true),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
        },
    ))
}
