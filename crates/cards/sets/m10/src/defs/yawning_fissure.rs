use crate::ids::YAWNING_FISSURE;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Yawning Fissure: Each opponent sacrifices a land of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(YAWNING_FISSURE, "Yawning Fissure", "{4}{R}").spell(
        vec![],
        Effect::PlayerSacrifices {
            player: PlayerRef::EachOpponent,
            filter: ObjectFilter::permanent().with_type(Land),
            count: Amount::Fixed(1),
        },
    )
}
