use crate::helpers::*;
use crate::ids::WALKING_SKYSCRAPER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Walking Skyscraper: This spell costs {1} less to cast for each modified creature you control. (Equipment, Auras you control, and counters are modifications.)
// Trample
// This creature has hexproof as long as it's untapped. (It can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALKING_SKYSCRAPER,
        "Walking Skyscraper",
        "{8}",
        &["Construct"],
        8,
        8,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: Some(creatures_you_control().modified(true)),
        condition: None,
    })
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().tapped(false),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
        },
    ))
}
