use crate::helpers::*;
use crate::ids::LILIANA_DEATHS_MAJESTY;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Liliana, Death's Majesty: +1: Create a 2/2 black Zombie creature token. Mill two cards.
// −3: Return target creature card from your graveyard to the battlefield. That creature is a black Zombie in addition to its other colors and types.
// −7: Destroy all non-Zombie creatures.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        LILIANA_DEATHS_MAJESTY,
        "Liliana, Death's Majesty",
        "{3}{B}{B}",
        "Liliana",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("akh", token_ids::ZOMBIE_2_2_BLACK), 1),
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(2),
                },
            ]),
        )
        .with_text("+1: Create a 2/2 black Zombie creature token. Mill two cards."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::seq(vec![
                // Rule 611.2e: it's a black Zombie as it enters.
                Effect::EntersWith {
                    what: Objects::Target(0),
                    changes: CharacteristicChanges {
                        add_colors: vec![Color::Black],
                        add_subtypes: strings(&["Zombie"]),
                        ..Default::default()
                    },
                },
                Effect::put_onto_battlefield(Objects::Target(0)),
            ]),
        )
        .with_text("−3: Return target creature card from your graveyard to the battlefield. That creature is a black Zombie in addition to its other colors and types."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().not_subtype("Zombie"),
            )),
        )
        .with_text("−7: Destroy all non-Zombie creatures."),
    )
}
