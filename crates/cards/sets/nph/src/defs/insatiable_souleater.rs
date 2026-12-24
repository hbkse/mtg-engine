use crate::helpers::*;
use crate::ids::INSATIABLE_SOULEATER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Insatiable Souleater: {G/P}: This creature gains trample until end of turn. ({G/P} can be paid with either {G} or 2 life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INSATIABLE_SOULEATER,
        "Insatiable Souleater",
        "{4}",
        &["Phyrexian", "Beast"],
        5,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{G/P}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Trample),
        )
        .with_text("{G/P}: This creature gains trample until end of turn. ({G/P} can be paid with either {G} or 2 life.)"),
    )
}
