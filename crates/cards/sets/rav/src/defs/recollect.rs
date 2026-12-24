use crate::ids::RECOLLECT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Recollect: Return target card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RECOLLECT, "Recollect", "{2}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().you_own(),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
