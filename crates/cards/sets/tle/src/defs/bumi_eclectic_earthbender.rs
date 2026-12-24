use crate::helpers::*;
use crate::ids::BUMI_ECLECTIC_EARTHBENDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::Predicate;

// Bumi, Eclectic Earthbender: When Bumi enters, earthbend 1. (Target land you control becomes a 0/0 creature with haste that's still a land. Put a +1/+1 counter on it. When it dies or is exiled, return it to the battlefield tapped.)
// Whenever Bumi attacks, put two +1/+1 counters on each land creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BUMI_ECLECTIC_EARTHBENDER,
        "Bumi, Eclectic Earthbender",
        "{3}{G}{G}",
        &["Human", "Noble", "Ally"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![land_you_control()],
            Effect::earthbend(0, 1),
        )
        .with_text("When Bumi enters, earthbend 1."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            put_counters(
                Objects::Matching(
                    creatures_you_control().with(Predicate::Type(vec![CardType::Land])),
                ),
                CounterKind::PlusOnePlusOne,
                2,
            ),
        )
        .with_text(
            "Whenever Bumi attacks, put two +1/+1 counters on each land creature you control.",
        ),
    )
}
