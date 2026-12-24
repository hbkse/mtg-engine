use crate::helpers::*;
use crate::ids::CONCLAVE_MENTOR;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;

// Conclave Mentor: If one or more +1/+1 counters would be put on a creature you control, that many plus one +1/+1 counters are put on that creature instead.
// When this creature dies, you gain life equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONCLAVE_MENTOR,
        "Conclave Mentor",
        "{G}{W}",
        &["Centaur", "Cleric"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::counters_put(
            creatures_you_control(),
            Some(CounterKind::PlusOnePlusOne),
            Who::Any,
        ),
        instead: Instead::plus(1),
    }))
    // Its power as it last existed on the battlefield (rule 603.10a).
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("When this creature dies, you gain life equal to its power."),
    )
}
