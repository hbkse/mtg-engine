use crate::helpers::*;
use crate::ids::TRESPASSING_SOULEATER;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Trespassing Souleater: {U/P}: This creature can't be blocked this turn. ({U/P} can be paid with either {U} or 2 life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRESPASSING_SOULEATER,
        "Trespassing Souleater",
        "{3}",
        &["Phyrexian", "Construct"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{U/P}")],
            vec![],
            Effect::restrict(Objects::This, Restriction::CantBeBlocked),
        )
        .with_text("{U/P}: This creature can't be blocked this turn. ({U/P} can be paid with either {U} or 2 life.)"),
    )
}
