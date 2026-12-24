use crate::ids::BANISHING_BETRAYAL;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Banishing Betrayal: Return target nonland permanent to its owner's hand. Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BANISHING_BETRAYAL, "Banishing Betrayal", "{1}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().not_type(Land))],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::surveil(1),
        ]),
    )
}
