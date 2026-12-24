use crate::ids::WATERWHIRL;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Waterwhirl: Return up to two target creatures to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WATERWHIRL, "Waterwhirl", "{4}{U}{U}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        Effect::ReturnToHand(Objects::EachTarget),
    )
}
