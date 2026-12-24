use crate::helpers::*;
use crate::ids::MARSH_CROCODILE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::mana::Color;

// Marsh Crocodile: When this creature enters, return a blue or black creature you control to its owner's hand.
// When this creature enters, each player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MARSH_CROCODILE, "Marsh Crocodile", "{2}{U}{B}", &["Crocodile"], 4, 4)
        .with_ability(return_on_enter(
            creatures_you_control().color(Color::Blue).color(Color::Black),
            "When this creature enters, return a blue or black creature you control to its owner's hand.",
        ))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                discard_for(1, PlayerRef::EachPlayer),
            )
            .with_text("When this creature enters, each player discards a card."),
        )
}
