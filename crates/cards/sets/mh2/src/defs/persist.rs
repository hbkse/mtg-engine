use crate::helpers::*;
use crate::ids::PERSIST;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Persist: Return target nonlegendary creature card from your graveyard to the battlefield with a -1/-1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PERSIST, "Persist", "{1}{B}").spell(
        vec![TargetSpec::object(
            creature_card_in_your_graveyard().not_supertype(Supertype::Legendary),
        )],
        Effect::PutOntoBattlefield {
            what: Objects::Target(0),
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![(CounterKind::MinusOneMinusOne, Amount::Fixed(1))],
        },
    )
}
