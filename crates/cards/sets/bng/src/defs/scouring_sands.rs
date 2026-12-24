use crate::helpers::*;
use crate::ids::SCOURING_SANDS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};

// Scouring Sands: Scouring Sands deals 1 damage to each creature your opponents control. Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SCOURING_SANDS, "Scouring Sands", "{1}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(opponents_creatures()),
                amount: Amount::Fixed(1),
            },
            Effect::scry(1),
        ]),
    )
}
