use crate::ids::ARTERIAL_FLOW;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Arterial Flow: Each opponent discards two cards. If you control a Vampire, each opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ARTERIAL_FLOW, "Arterial Flow", "{1}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Discard {
                player: PlayerRef::EachOpponent,
                count: Some(Amount::Fixed(2)),
            },
            Effect::when(
                crate::helpers::you_control_one(ObjectFilter::permanent().subtype("Vampire")),
                Effect::seq(vec![
                    Effect::LoseLife {
                        player: PlayerRef::EachOpponent,
                        amount: Amount::Fixed(2),
                    },
                    Effect::gain_life(2),
                ]),
            ),
        ]),
    )
}
