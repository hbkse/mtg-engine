use crate::ids::DECOY_PLOY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Decoy Ploy: Choose one or both —
// • Return target Villain card from your graveyard to your hand.
// • Return target Hero card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    let mode = |subtype: &str| {
        (
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().subtype(subtype).you_own(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
    };
    CardDefinition::instant(DECOY_PLOY, "Decoy Ploy", "{1}{B}")
        .modal_choose(2, false, vec![mode("Villain"), mode("Hero")])
        .choosing_at_least(1)
}
