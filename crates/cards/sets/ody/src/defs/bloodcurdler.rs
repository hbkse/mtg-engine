use crate::helpers::*;
use crate::ids::BLOODCURDLER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Bloodcurdler: Flying
// At the beginning of your upkeep, mill a card.
// Threshold — As long as there are seven or more cards in your graveyard, this creature gets +1/+1 and has "At the beginning of your end step, exile two cards from your graveyard."
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLOODCURDLER, "Bloodcurdler", "{1}{B}", &["Horror"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of your upkeep, mill a card."),
        )
        .with_ability(threshold_pump(1, 1))
        .with_ability(threshold_has(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                exile_from_graveyard(PlayerRef::Controller, 2),
            )
            .with_text("At the beginning of your end step, exile two cards from your graveyard."),
        ))
}
