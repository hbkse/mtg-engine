use crate::helpers::*;
use crate::ids::CONCLAVE_PHALANX;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Conclave Phalanx: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// When this creature enters, you gain 1 life for each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONCLAVE_PHALANX,
        "Conclave Phalanx",
        "{4}{W}",
        &["Human", "Soldier"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Convoke])
    .with_ability(
        Ability::when_enters(Effect::GainLife {
            player: mtg_engine_core::effect::PlayerRef::Controller,
            amount: count(creatures_you_control()),
        })
        .with_text("When this creature enters, you gain 1 life for each creature you control."),
    )
}
