use crate::helpers::*;
use crate::ids::DARIGAAZS_CHARM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Darigaaz's Charm: Choose one —
// • Return target creature card from your graveyard to your hand.
// • Darigaaz's Charm deals 3 damage to any target.
// • Target creature gets +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DARIGAAZS_CHARM, "Darigaaz's Charm", "{B}{R}{G}").modal(vec![
        (
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
        (vec![TargetSpec::any_target()], Effect::damage(3, 0)),
        (vec![TargetSpec::creature()], Effect::pump(0, 3, 3)),
    ])
}
