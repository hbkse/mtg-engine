use crate::ids::KRAGMA_BUTCHER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Kragma Butcher: Inspired — Whenever this creature becomes untapped, it gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRAGMA_BUTCHER,
        "Kragma Butcher",
        "{2}{R}",
        &["Minotaur", "Warrior"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_untapped(ObjectFilter::attached_self()),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text(
            "Inspired — Whenever this creature becomes untapped, it gets +2/+0 until end of turn.",
        ),
    )
}
