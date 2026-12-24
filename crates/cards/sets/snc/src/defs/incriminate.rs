use crate::ids::INCRIMINATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Incriminate: Choose two target creatures controlled by the same player. That player sacrifices one of them of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INCRIMINATE, "Incriminate", "{1}{B}").spell(
        vec![
            TargetSpec::creature(),
            // Rule 601.2c: "controlled by the same player".
            TargetSpec::creature().same_controller_as(0),
        ],
        // Rule 701.21a: "that player" sacrifices one of those targets still
        // legal (608.2b); only the player controlling them has any.
        Effect::PlayerSacrifices {
            player: PlayerRef::EachPlayer,
            filter: ObjectFilter::creature().among_targets(),
            count: Amount::Fixed(1),
        },
    )
}
