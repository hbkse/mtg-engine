use crate::helpers::*;
use crate::ids::ARMORCRAFT_JUDGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::object::CounterKind;

// Armorcraft Judge: When this creature enters, draw a card for each creature you control with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARMORCRAFT_JUDGE,
        "Armorcraft Judge",
        "{3}{G}",
        &["Elf", "Artificer"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::DrawCards {
            player: PlayerRef::Controller,
            count: count(creatures_you_control().with_counter(CounterKind::PlusOnePlusOne)),
        })
        .with_text("When this creature enters, draw a card for each creature you control with a +1/+1 counter on it."),
    )
}
