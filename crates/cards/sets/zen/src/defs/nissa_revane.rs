use crate::helpers::*;
use crate::ids::NISSA_REVANE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Nissa Revane: +1: Search your library for a card named Nissa's Chosen, put it onto the battlefield, then shuffle.
// +1: You gain 2 life for each Elf you control.
// −7: Search your library for any number of Elf creature cards, put them onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(NISSA_REVANE, "Nissa Revane", "{2}{G}{G}", "Nissa", 2)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library().named("Nissa's Chosen"),
                    1,
                    CardDestination::Battlefield,
                ),
            )
            .with_text("+1: Search your library for a card named Nissa's Chosen, put it onto the battlefield, then shuffle."),
        )
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Scaled(
                        Box::new(count(ObjectFilter::permanent().subtype("Elf").you_control())),
                        2,
                    ),
                },
            )
            .with_text("+1: You gain 2 life for each Elf you control."),
        )
        .with_ability(
            Ability::loyalty(
                -7,
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library()
                        .with_type(CardType::Creature)
                        .subtype("Elf"),
                    u32::MAX,
                    CardDestination::Battlefield,
                ),
            )
            .with_text("−7: Search your library for any number of Elf creature cards, put them onto the battlefield, then shuffle."),
        )
}
