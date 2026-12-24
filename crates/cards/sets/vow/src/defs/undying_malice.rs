use crate::ids::UNDYING_MALICE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Undying Malice: Until end of turn, target creature gains "When this creature dies, return it to the battlefield tapped under its owner's control with a +1/+1 counter on it."
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNDYING_MALICE, "Undying Malice", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::gain_ability(
            Objects::Target(0),
            *Box::new(Ability::when_dies(Effect::PutOntoBattlefield {
                what: Objects::This,
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(1))],
            })),
        ),
    )
}
