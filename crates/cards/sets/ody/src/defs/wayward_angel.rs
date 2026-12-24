use crate::helpers::*;
use crate::ids::WAYWARD_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Wayward Angel: Flying, vigilance
// Threshold — As long as there are seven or more cards in your graveyard, this creature gets +3/+3, is black, has trample, and has "At the beginning of your upkeep, sacrifice a creature."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAYWARD_ANGEL,
        "Wayward Angel",
        "{4}{W}{W}",
        &["Angel", "Horror"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(threshold_pump(3, 3))
    .with_ability(threshold_becomes(
        Color::Black,
        vec![
            Ability::Keyword(Keyword::Trample),
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PlayerSacrifices {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of your upkeep, sacrifice a creature."),
        ],
    ))
}
