use crate::helpers::*;
use crate::ids::REGAL_FORCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;

// Regal Force: When this creature enters, draw a card for each green creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REGAL_FORCE,
        "Regal Force",
        "{4}{G}{G}{G}",
        &["Elemental"],
        5,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            // Counted as it resolves: this creature counts itself.
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: count(creatures_you_control().color(Color::Green)),
            },
        )
        .with_text("When this creature enters, draw a card for each green creature you control."),
    )
}
