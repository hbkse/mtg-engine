use crate::ids::DISSECTION_PRACTICE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Dissection Practice: Target opponent loses 1 life and you gain 1 life.
// Up to one target creature gets +1/+1 until end of turn.
// Up to one target creature gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISSECTION_PRACTICE, "Dissection Practice", "{B}").spell(
        vec![
            TargetSpec::opponent(),
            TargetSpec::creature().optional().separate_word(),
            TargetSpec::creature().optional().separate_word(),
        ],
        Effect::seq(vec![
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(1),
            },
            Effect::gain_life(1),
            Effect::pump(1, 1, 1),
            Effect::pump(2, -1, -1),
        ]),
    )
}
