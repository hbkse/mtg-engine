use crate::ids::CAPTIVATING_GYRE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Captivating Gyre: Return up to three target creatures to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CAPTIVATING_GYRE, "Captivating Gyre", "{4}{U}{U}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(3))],
        Effect::ReturnToHand(Objects::EachTarget),
    )
}
