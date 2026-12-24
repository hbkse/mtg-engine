use crate::ids::UNHOLY_INDENTURE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Unholy Indenture: Enchant creature
// When enchanted creature dies, return that card to the battlefield under your control with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        UNHOLY_INDENTURE,
        "Unholy Indenture",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        // Rule 603.10a: a leaves-the-battlefield trigger looks back; the card
        // is found in the graveyard.
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::Triggering,
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(1))],
            },
        )
        .with_text("When enchanted creature dies, return that card to the battlefield under your control with a +1/+1 counter on it."),
    )
}
