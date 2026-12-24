use crate::ids::PLAGUEMAW_BEAST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Plaguemaw Beast: {T}, Sacrifice a creature: Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLAGUEMAW_BEAST,
        "Plaguemaw Beast",
        "{3}{G}{G}",
        &["Phyrexian", "Beast"],
        4,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeMatching(ObjectFilter::creature())],
            vec![],
            Effect::Proliferate,
        )
        .with_text("{T}, Sacrifice a creature: Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)"),
    )
}
