use crate::helpers::*;
use crate::ids::OZOLITH_THE_SHATTERED_SPIRE;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Ozolith, the Shattered Spire: If one or more +1/+1 counters would be put on an artifact or creature you control, that many plus one +1/+1 counters are put on it instead.
// {1}{G}, {T}: Put a +1/+1 counter on target artifact or creature you control. Activate only as a sorcery.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        OZOLITH_THE_SHATTERED_SPIRE,
        "Ozolith, the Shattered Spire",
        "{1}{G}",
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::counters_put(
            artifact_or_creature().you_control(),
            Some(CounterKind::PlusOnePlusOne),
            Who::Any,
        ),
        instead: Instead::plus(1),
    }))
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{1}{G}"), Cost::Tap],
            vec![TargetSpec::object(artifact_or_creature().you_control())],
            plus_one_counter(mtg_engine_core::effect::Objects::Target(0)),
        )
        .with_text("{1}{G}, {T}: Put a +1/+1 counter on target artifact or creature you control. Activate only as a sorcery."),
    )
    .with_ability(Ability::cycling("{2}"))
}
