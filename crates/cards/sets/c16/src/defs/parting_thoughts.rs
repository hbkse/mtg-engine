use crate::helpers::*;
use crate::ids::PARTING_THOUGHTS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Parting Thoughts: Destroy target creature. You draw X cards and you lose X life, where X is the number of counters on that creature.
pub fn card() -> CardDefinition {
    // Rule 608.2h: every kind of counter, as it last existed on the battlefield.
    let counters = || Amount::Quantity {
        of: Objects::Target(0),
        what: Quantity::TotalCounters,
    };
    CardDefinition::sorcery(PARTING_THOUGHTS, "Parting Thoughts", "{2}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: counters(),
            },
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: counters(),
            },
        ]),
    )
}
