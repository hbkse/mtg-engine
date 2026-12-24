use crate::helpers::*;
use crate::ids::DROMOKA_DUNECASTER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dromoka Dunecaster: {1}{W}, {T}: Tap target creature without flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DROMOKA_DUNECASTER,
        "Dromoka Dunecaster",
        "{W}",
        &["Human", "Wizard"],
        0,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().without_keyword(Keyword::Flying),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{1}{W}, {T}: Tap target creature without flying."),
    )
}
