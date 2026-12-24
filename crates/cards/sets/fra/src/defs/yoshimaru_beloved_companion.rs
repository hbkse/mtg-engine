use crate::helpers::*;
use crate::ids::YOSHIMARU_BELOVED_COMPANION;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Yoshimaru, Beloved Companion: If one or more +1/+1 counters would be put on a creature you control, that many plus one +1/+1 counters are put on it instead.
// {6}: Put a +1/+1 counter on target legendary creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YOSHIMARU_BELOVED_COMPANION,
        "Yoshimaru, Beloved Companion",
        "{2}{W}",
        &["Dog"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::counters_put(
            creatures_you_control(),
            Some(CounterKind::PlusOnePlusOne),
            mtg_engine_core::ability::Who::Any,
        ),
        instead: Instead::plus(1),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{6}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().supertype(Supertype::Legendary),
            )],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("{6}: Put a +1/+1 counter on target legendary creature."),
    )
}
