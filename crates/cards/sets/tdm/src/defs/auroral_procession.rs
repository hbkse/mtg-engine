use crate::ids::AURORAL_PROCESSION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Auroral Procession: Return target card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AURORAL_PROCESSION, "Auroral Procession", "{G}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().you_own(),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
