use crate::helpers::*;
use crate::ids::PRIEST_OF_THE_WAKENING_SUN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Priest of the Wakening Sun: At the beginning of your upkeep, you may reveal a Dinosaur card from your hand. If you do, you gain 2 life.
// {3}{W}{W}, Sacrifice this creature: Search your library for a Dinosaur card, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIEST_OF_THE_WAKENING_SUN,
        "Priest of the Wakening Sun",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Behold {
                    filter: ObjectFilter::card_in_hand().subtype("Dinosaur"),
                },
                then: Some(Box::new(Effect::gain_life(2))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your upkeep, you may reveal a Dinosaur card from your hand. If you do, you gain 2 life."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}{W}"), Cost::SacrificeThis],
            vec![],
            Effect::search_library(
                ObjectFilter::card_in_library().subtype("Dinosaur"),
                1,
                CardDestination::Hand,
            ),
        )
        .with_text("{3}{W}{W}, Sacrifice this creature: Search your library for a Dinosaur card, reveal it, put it into your hand, then shuffle."),
    )
}
