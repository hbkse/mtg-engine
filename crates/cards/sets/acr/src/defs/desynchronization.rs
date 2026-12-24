use crate::helpers::*;
use crate::ids::DESYNCHRONIZATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Desynchronization: Return each nonland permanent that's not historic to its owner's hand. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DESYNCHRONIZATION, "Desynchronization", "{2}{U}{U}").spell(
        vec![],
        Effect::ReturnToHand(Objects::Matching(
            nonland_permanent().except(ObjectFilter::permanent().historic()),
        )),
    )
}
