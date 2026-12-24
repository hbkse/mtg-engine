use crate::helpers::*;
use crate::ids::THEFT_OF_DREAMS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Theft of Dreams: Draw a card for each tapped creature target opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THEFT_OF_DREAMS, "Theft of Dreams", "{2}{U}").spell(
        vec![TargetSpec::opponent()],
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: count(
                ObjectFilter::creature()
                    .tapped(true)
                    .controlled_by_target(0),
            ),
        },
    )
}
