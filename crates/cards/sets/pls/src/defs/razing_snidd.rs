use crate::helpers::*;
use crate::ids::RAZING_SNIDD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Razing Snidd: When this creature enters, return a black or red creature you control to its owner's hand.
// When this creature enters, each player sacrifices a land of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAZING_SNIDD, "Razing Snidd", "{4}{B}{R}", &["Beast"], 3, 3)
        .with_ability(return_on_enter(
            creatures_you_control().color(Color::Black).color(Color::Red),
            "When this creature enters, return a black or red creature you control to its owner's hand.",
        ))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::EachPlayer,
                    filter: ObjectFilter::permanent().with_type(CardType::Land),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("When this creature enters, each player sacrifices a land of their choice."),
        )
}
