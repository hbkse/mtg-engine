use crate::helpers::*;
use crate::ids::PRIDEMALKIN;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Pridemalkin: When this creature enters, put a +1/+1 counter on target creature you control.
// Each creature you control with a +1/+1 counter on it has trample. (It can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PRIDEMALKIN, "Pridemalkin", "{2}{G}", &["Cat"], 2, 1)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                plus_one_counter(Objects::Target(0)),
            )
            .with_text(
                "When this creature enters, put a +1/+1 counter on target creature you control.",
            ),
        )
        .with_ability(Ability::grant(
            creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
            Trample,
        ))
}
