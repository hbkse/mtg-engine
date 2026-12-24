use crate::helpers::land_you_control;
use crate::ids::DAI_LI_AGENTS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Dai Li Agents: When this creature enters, earthbend 1, then earthbend 1. (To earthbend 1, target land you control becomes a 0/0 creature with haste that's still a land. Put a +1/+1 counter on it. When it dies or is exiled, return it to the battlefield tapped.)
// Whenever this creature attacks, each opponent loses X life and you gain X life, where X is the number of creatures you control with +1/+1 counters on them.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAI_LI_AGENTS,
        "Dai Li Agents",
        "{3}{B}{G}",
        &["Human", "Soldier"],
        3,
        4,
    )
    .with_ability(
        // Each earthbend has its own "target", so both may choose the
        // same land (rule 115.3).
        Ability::triggered(
            Trigger::this_enters(),
            vec![land_you_control(), land_you_control().separate_word()],
            Effect::seq(vec![Effect::earthbend(0, 1), Effect::earthbend(1, 1)]),
        )
        .with_text("When this creature enters, earthbend 1, then earthbend 1. (To earthbend 1, target land you control becomes a 0/0 creature with haste that's still a land. Put a +1/+1 counter on it. When it dies or is exiled, return it to the battlefield tapped.)"),
    )
    .with_ability({
        let x = Amount::Aggregate {
            over: Objects::Matching(
                ObjectFilter::creature()
                    .you_control()
                    .with_counter(CounterKind::PlusOnePlusOne),
            ),
            what: Aggregate::Count,
        };
        Ability::when_attacks(Effect::seq(vec![
            Effect::LoseLife {
                player: PlayerRef::EachOpponent,
                amount: x.clone(),
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: x,
            },
        ]))
        .with_text("Whenever this creature attacks, each opponent loses X life and you gain X life, where X is the number of creatures you control with +1/+1 counters on them.")
    })
}
