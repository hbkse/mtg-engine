use crate::helpers::*;
use crate::ids::COPPER_LONGLEGS;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Copper Longlegs: Reach
// {1}{G}, Sacrifice this creature: Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COPPER_LONGLEGS,
        "Copper Longlegs",
        "{1}{G}",
        &["Phyrexian", "Spider"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}"), Cost::SacrificeThis],
            vec![],
            Effect::Proliferate,
        )
        .with_text("{1}{G}, Sacrifice this creature: Proliferate."),
    )
}
