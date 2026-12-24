use crate::ids::STAR_CROWNED_STAG;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Star-Crowned Stag: Whenever this creature attacks, tap target creature defending player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STAR_CROWNED_STAG,
        "Star-Crowned Stag",
        "{3}{W}",
        &["Elk"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text(
            "Whenever this creature attacks, tap target creature defending player controls.",
        ),
    )
}
