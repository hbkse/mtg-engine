use crate::helpers::*;
use crate::ids::BRISTLING_HYDRA;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Hexproof};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Bristling Hydra: When this creature enters, you get {E}{E}{E} (three energy counters).
// Pay {E}{E}{E}: Put a +1/+1 counter on this creature. It gains hexproof until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRISTLING_HYDRA, "Bristling Hydra", "{2}{G}{G}", &["Hydra"], 4, 3)
        .with_ability(
            Ability::when_enters(Effect::energy(PlayerRef::Controller, 3))
                .with_text("When this creature enters, you get {E}{E}{E} (three energy counters)."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::PayEnergy(3)],
                vec![],
                Effect::seq(vec![
                    plus_one_counter(Objects::This),
                    Effect::gain_keyword(Objects::This, Hexproof),
                ]),
            )
            .with_text("Pay {E}{E}{E}: Put a +1/+1 counter on this creature. It gains hexproof until end of turn."),
        )
}
