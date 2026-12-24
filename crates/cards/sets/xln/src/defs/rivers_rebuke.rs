use crate::ids::RIVERS_REBUKE;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// River's Rebuke: Return all nonland permanents target player controls to their owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RIVERS_REBUKE, "River's Rebuke", "{4}{U}{U}").spell(
        vec![TargetSpec::player()],
        Effect::ReturnToHand(Objects::Matching(
            ObjectFilter::permanent()
                .not_type(Land)
                .controlled_by_target(0),
        )),
    )
}
