use crate::ids::READ_THE_TIDES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Read the Tides: Choose one —
// • Draw three cards.
// • Return up to two target creatures to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(READ_THE_TIDES, "Read the Tides", "{5}{U}").modal(vec![
        (vec![], Effect::draw(3)),
        (
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::ReturnToHand(Objects::EachTarget),
        ),
    ])
}
