use crate::helpers::*;
use crate::ids::VRASKAS_FALL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Vraska's Fall: Each opponent sacrifices a creature or planeswalker of their choice and gets a poison counter.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VRASKAS_FALL, "Vraska's Fall", "{2}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: creature_or_planeswalker(),
                count: Amount::Fixed(1),
            },
            Effect::poison_counters(PlayerRef::EachOpponent, 1),
        ]),
    )
}
