use crate::helpers::*;
use crate::ids::DISRUPT_DECORUM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Disrupt Decorum: Goad all creatures you don't control. (Until your next turn, those creatures attack each combat if able and attack a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DISRUPT_DECORUM, "Disrupt Decorum", "{2}{R}{R}").spell(
        vec![],
        Effect::goad(Objects::Matching(opponents_creatures())),
    )
}
