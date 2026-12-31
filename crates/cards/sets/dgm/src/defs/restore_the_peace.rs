use crate::ids::RESTORE_THE_PEACE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Restore the Peace: Return each creature that dealt damage this turn to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RESTORE_THE_PEACE, "Restore the Peace", "{1}{W}{U}").spell(
        vec![],
        Effect::ReturnToHand(Objects::Matching(
            ObjectFilter::creature().that_dealt_damage_this_turn(),
        )),
    )
}
