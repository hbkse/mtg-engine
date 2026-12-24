use crate::ids::ORCHARD_ELEMENTAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;

// Orchard Elemental: Council's dilemma — When this creature enters, starting with you, each player votes for sprout or harvest. Put two +1/+1 counters on this creature for each sprout vote. You gain 3 life for each harvest vote.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORCHARD_ELEMENTAL,
        "Orchard Elemental",
        "{5}{G}",
        &["Elemental"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::vote(&["sprout", "harvest"]),
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Scaled(Box::new(Amount::votes(0)), 2),
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Scaled(Box::new(Amount::votes(1)), 3),
            },
        ]))
        .with_text("Council's dilemma — When this creature enters, starting with you, each player votes for sprout or harvest. Put two +1/+1 counters on this creature for each sprout vote. You gain 3 life for each harvest vote."),
    )
}
