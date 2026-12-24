use crate::helpers::*;
use crate::ids::KOR_SCYTHEMASTER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kor Scythemaster: This creature has first strike as long as it's attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOR_SCYTHEMASTER,
        "Kor Scythemaster",
        "{2}{W}",
        &["Kor", "Soldier", "Ally"],
        3,
        1,
    )
    .with_ability(self_static(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().attacking(),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
}
