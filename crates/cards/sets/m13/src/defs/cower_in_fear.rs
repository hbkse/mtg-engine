use crate::helpers::*;
use crate::ids::COWER_IN_FEAR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Cower in Fear: Creatures your opponents control get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COWER_IN_FEAR, "Cower in Fear", "{1}{B}{B}").spell(
        vec![],
        Effect::Pump {
            what: Objects::Matching(opponents_creatures()),
            power: Amount::Fixed(-1),
            toughness: Amount::Fixed(-1),
        },
    )
}
