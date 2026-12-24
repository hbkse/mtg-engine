use crate::ids::REBORN_HOPE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Reborn Hope: Return target multicolored card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REBORN_HOPE, "Reborn Hope", "{G}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .owned_by(ControllerFilter::You)
                .multicolored(),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
