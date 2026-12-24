use crate::ids::GUARDIAN_OF_THE_GREAT_DOOR;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Guardian of the Great Door: As an additional cost to cast this spell, tap four untapped artifacts, creatures, and/or lands you control.
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUARDIAN_OF_THE_GREAT_DOOR,
        "Guardian of the Great Door",
        "{W}{W}",
        &["Angel"],
        4,
        4,
    )
    .with_ability(Ability::AdditionalCost(Cost::tap_matching(
        ObjectFilter::permanent()
            .with(Predicate::Type(vec![
                CardType::Artifact,
                CardType::Creature,
                CardType::Land,
            ]))
            .you_control()
            .tapped(false),
        4,
    )))
    .with_keywords(&[Flying])
}
