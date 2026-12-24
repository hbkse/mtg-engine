use crate::ids::DOMESTICATED_HYDRA;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Domesticated Hydra: {X}{G}{G}{G}: Monstrosity X. (If this creature isn't monstrous, put X +1/+1 counters on it and it becomes monstrous.)
// As long as this creature is monstrous, it has trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOMESTICATED_HYDRA,
        "Domesticated Hydra",
        "{2}{G}{G}",
        &["Hydra"],
        3,
        3,
    )
    .with_ability(Ability::monstrosity_x("{X}{G}{G}{G}"))
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().monstrous(true),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Trample)),
        },
    ))
}
