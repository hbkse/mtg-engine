use crate::helpers::*;
use crate::ids::ARTIFICIAL_ANOMALY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Artificial Anomaly: {T}: Add {C}.
// {3}{B}, {T}, Sacrifice this land: Each opponent loses 2 life and you gain 2 life. Create a tapped Planet land token named New Planet with "{T}: Add one mana of any color."
pub fn card() -> CardDefinition {
    trk_anomaly(
        ARTIFICIAL_ANOMALY,
        "Artificial Anomaly",
        "{3}{B}",
        vec![],
        drain_each_opponent_two(),
        "{3}{B}, {T}, Sacrifice this land: Each opponent loses 2 life and you gain 2 life. Create a tapped Planet land token named New Planet with \"{T}: Add one mana of any color.\"",
    )
}

fn drain_each_opponent_two() -> Effect {
    Effect::seq(vec![
        Effect::LoseLife {
            player: mtg_engine_core::effect::PlayerRef::EachOpponent,
            amount: mtg_engine_core::effect::Amount::Fixed(2),
        },
        Effect::gain_life(2),
    ])
}
