use crate::helpers::*;
use crate::ids::INSCRIPTION_OF_ABUNDANCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Inscription of Abundance: Kicker {2}{G}
// Choose one. If this spell was kicked, choose any number instead.
// • Put two +1/+1 counters on target creature.
// • Target player gains X life, where X is the greatest power among creatures they control.
// • Target creature you control fights target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        INSCRIPTION_OF_ABUNDANCE,
        "Inscription of Abundance",
        "{1}{G}",
    )
    .with_ability(Ability::kicker("{2}{G}"))
    .modal(vec![
        (
            vec![TargetSpec::creature()],
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 2),
        ),
        (
            vec![TargetSpec::player()],
            Effect::GainLife {
                player: PlayerRef::Target(0),
                amount: Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::creature().controlled_by_target(0)),
                    what: Aggregate::GreatestPower,
                },
            },
        ),
        (
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::object(opponents_creature()),
            ],
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            },
        ),
    ])
    .choosing_more_if(Condition::Kicked, 1, 3)
}
