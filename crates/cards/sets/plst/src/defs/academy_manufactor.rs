use crate::helpers::token;
use crate::ids::ACADEMY_MANUFACTOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Academy Manufactor: If you would create a Clue, Food, or Treasure token, instead create one of each.
pub fn card() -> CardDefinition {
    let named = |subtype: &str| ObjectFilter::permanent().subtype(subtype);
    CardDefinition::creature(
        ACADEMY_MANUFACTOR,
        "Academy Manufactor",
        "{3}",
        &["Assembly-Worker"],
        1,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::TokensCreated {
            by: Who::Any,
            what: Some(ObjectFilter::permanent().you_own().any_of(vec![
                named("Clue"),
                named("Food"),
                named("Treasure"),
            ])),
        },
        instead: Instead::CreateOneOfEach(vec![
            token("mh2", token_ids::CLUE),
            token("mh2", token_ids::FOOD),
            token("mh2", token_ids::TREASURE),
        ]),
    }))
}
