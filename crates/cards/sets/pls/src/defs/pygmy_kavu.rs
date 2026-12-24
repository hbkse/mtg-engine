use crate::helpers::*;
use crate::ids::PYGMY_KAVU;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Pygmy Kavu: When this creature enters, draw a card for each black creature your opponents control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PYGMY_KAVU, "Pygmy Kavu", "{3}{G}", &["Kavu"], 1, 2).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: count(
                    ObjectFilter::creature()
                        .opponent_controls()
                        .color(Color::Black),
                ),
            },
        )
        .with_text("When this creature enters, draw a card for each black creature your opponents control."),
    )
}
