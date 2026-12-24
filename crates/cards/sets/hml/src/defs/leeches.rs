use crate::helpers::*;
use crate::ids::LEECHES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Leeches: Target player loses all poison counters. Leeches deals that much damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LEECHES, "Leeches", "{1}{W}{W}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::RemovePlayerCounters {
                player: PlayerRef::Target(0),
                counter: CounterKind::poison(),
                count: Amount::poison_counters(PlayerRef::Target(0)),
            }
            .named("lost"),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::named("lost"),
            },
        ]),
    )
}
