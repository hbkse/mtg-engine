use crate::helpers::*;
use crate::ids::SIMIAN_SIMULACRUM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Simian Simulacrum: When this creature enters, put two +1/+1 counters on target creature you control.
// Unearth {2}{G}{G} ({2}{G}{G}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIMIAN_SIMULACRUM,
        "Simian Simulacrum",
        "{3}",
        &["Ape"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control())],
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 2),
        )
        .with_text(
            "When this creature enters, put two +1/+1 counters on target creature you control.",
        ),
    )
    .with_ability(Ability::unearth("{2}{G}{G}"))
}
