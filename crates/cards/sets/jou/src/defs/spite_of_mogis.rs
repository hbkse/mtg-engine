use crate::helpers::*;
use crate::ids::SPITE_OF_MOGIS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Spite of Mogis: Spite of Mogis deals damage to target creature equal to the number of instant and sorcery cards in your graveyard. Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPITE_OF_MOGIS, "Spite of Mogis", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(instant_or_sorcery_in_your_graveyard()),
            },
            Effect::scry(1),
        ]),
    )
}
