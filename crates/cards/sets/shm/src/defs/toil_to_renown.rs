use crate::helpers::*;
use crate::ids::TOIL_TO_RENOWN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Toil to Renown: You gain 1 life for each tapped artifact, creature, and land you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TOIL_TO_RENOWN, "Toil to Renown", "{1}{G}").spell(
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            // Each permanent counts once, whatever its types.
            amount: count(
                ObjectFilter::permanent()
                    .any_type(&[CardType::Artifact, CardType::Creature, CardType::Land])
                    .you_control()
                    .tapped(true),
            ),
        },
    )
}
