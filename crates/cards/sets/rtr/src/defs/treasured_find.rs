use crate::ids::TREASURED_FIND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Treasured Find: Return target card from your graveyard to your hand. Exile Treasured Find.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TREASURED_FIND, "Treasured Find", "{B}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().you_own(),
        )],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            // Rule 608.2n: exiled as it finishes resolving.
            Effect::exile(Objects::This),
        ]),
    )
}
