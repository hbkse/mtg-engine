use crate::ids::SUNDER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sunder: Return all lands to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUNDER, "Sunder", "{3}{U}{U}").spell(
        vec![],
        Effect::ReturnToHand(Objects::Matching(
            ObjectFilter::permanent().with_type(CardType::Land),
        )),
    )
}
