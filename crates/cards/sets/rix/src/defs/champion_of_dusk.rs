use crate::helpers::*;
use crate::ids::CHAMPION_OF_DUSK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Champion of Dusk: When this creature enters, you draw X cards and you lose X life, where X is the number of Vampires you control.
pub fn card() -> CardDefinition {
    let x = || count(ObjectFilter::permanent().subtype("Vampire").you_control());
    CardDefinition::creature(
        CHAMPION_OF_DUSK,
        "Champion of Dusk",
        "{3}{B}{B}",
        &["Vampire", "Knight"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: x(),
            },
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: x(),
            },
        ]))
        .with_text("When this creature enters, you draw X cards and you lose X life, where X is the number of Vampires you control."),
    )
}
