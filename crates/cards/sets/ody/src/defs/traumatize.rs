use crate::helpers::*;
use crate::ids::TRAUMATIZE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, TargetSpec};

// Traumatize: Target player mills half their library, rounded down.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRAUMATIZE, "Traumatize", "{3}{U}{U}").spell(
        vec![TargetSpec::player()],
        Effect::Mill {
            player: PlayerRef::Target(0),
            count: Amount::Half {
                of: Box::new(count(
                    ObjectFilter::in_zone(FilterZone::Library)
                        .owned_by(ControllerFilter::TargetPlayer(0)),
                )),
                round_up: false,
            },
        },
    )
}
