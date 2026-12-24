use crate::helpers::*;
use crate::ids::GANDALFS_SANCTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Gandalf's Sanction: Gandalf's Sanction deals X damage to target creature, where X is the number of instant and sorcery cards in your graveyard. Excess damage is dealt to that creature's controller instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GANDALFS_SANCTION, "Gandalf's Sanction", "{1}{U}{R}").spell(
        vec![TargetSpec::creature()],
        // Rule 120.4a: excess damage. This isn't in the graveyard yet.
        Effect::DealDamageWithExcessTo {
            from: Objects::This,
            to: Objects::Target(0),
            amount: count(instant_or_sorcery_in_your_graveyard()),
            excess_to: PlayerRef::ControllerOfTarget(0),
        },
    )
}
