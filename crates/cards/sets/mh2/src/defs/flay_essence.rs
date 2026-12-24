use crate::ids::FLAY_ESSENCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Flay Essence: Exile target creature or planeswalker. You gain life equal to the number of counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLAY_ESSENCE, "Flay Essence", "{1}{B}{B}").spell(
        vec![TargetSpec::creature_or_planeswalker()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)),
            // Rule 608.2h: every counter on it, as it last existed.
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::TotalCounters,
                },
            },
        ]),
    )
}
