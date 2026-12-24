use crate::ids::ELVEN_CACHE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elven Cache: Return target card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ELVEN_CACHE, "Elven Cache", "{2}{G}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().you_own(),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
