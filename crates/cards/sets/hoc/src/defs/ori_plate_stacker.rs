use crate::helpers::*;
use crate::ids::ORI_PLATE_STACKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Ori, Plate Stacker: When Ori enters, destroy all artifacts and enchantments your opponents control. You gain 1 life for each permanent destroyed this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORI_PLATE_STACKER,
        "Ori, Plate Stacker",
        "{5}{W}{W}",
        &["Dwarf", "Bard"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Destroy(Objects::Matching(
                artifact_or_enchantment().opponent_controls(),
            ))
            .named("destroyed"),
            // Rule 701.8a: only those actually destroyed.
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("destroyed"),
            },
        ]))
        .with_text("When Ori enters, destroy all artifacts and enchantments your opponents control. You gain 1 life for each permanent destroyed this way."),
    )
}
