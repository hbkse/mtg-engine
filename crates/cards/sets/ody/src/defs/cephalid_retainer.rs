use crate::helpers::*;
use crate::ids::CEPHALID_RETAINER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cephalid Retainer: {U}{U}: Tap target creature without flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CEPHALID_RETAINER,
        "Cephalid Retainer",
        "{2}{U}{U}",
        &["Octopus"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}{U}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().without_keyword(Keyword::Flying),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{U}{U}: Tap target creature without flying."),
    )
}
