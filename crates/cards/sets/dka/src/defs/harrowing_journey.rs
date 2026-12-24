use crate::helpers::*;
use crate::ids::HARROWING_JOURNEY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Harrowing Journey: Target player draws three cards and loses 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HARROWING_JOURNEY, "Harrowing Journey", "{4}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(3),
            },
            lose(3, PlayerRef::Target(0)),
        ]),
    )
}
