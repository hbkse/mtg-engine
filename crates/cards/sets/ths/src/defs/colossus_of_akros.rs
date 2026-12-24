use crate::ids::COLOSSUS_OF_AKROS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Colossus of Akros: Defender, indestructible
// {10}: Monstrosity 10. (If this creature isn't monstrous, put ten +1/+1 counters on it and it becomes monstrous.)
// As long as this creature is monstrous, it has trample and can attack as though it didn't have defender.
pub fn card() -> CardDefinition {
    let monstrous = || Condition::Matches {
        what: Objects::This,
        filter: ObjectFilter::permanent().monstrous(true),
    };
    CardDefinition::creature(
        COLOSSUS_OF_AKROS,
        "Colossus of Akros",
        "{8}",
        &["Golem"],
        10,
        10,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Defender, Keyword::Indestructible])
    .with_ability(Ability::monstrosity(10, "{10}"))
    .with_ability(Ability::as_long_as(
        monstrous(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Trample)),
        },
    ))
    .with_ability(Ability::as_long_as(
        monstrous(),
        StaticAbility::AttackAsThoughNoDefender {
            filter: ObjectFilter::attached_self(),
        },
    ))
}
