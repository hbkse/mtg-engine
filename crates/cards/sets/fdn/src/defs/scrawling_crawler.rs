use crate::helpers::*;
use crate::ids::SCRAWLING_CRAWLER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Scrawling Crawler: At the beginning of your upkeep, each player draws a card. Whenever an opponent draws a card, that player loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCRAWLING_CRAWLER,
        "Scrawling Crawler",
        "{3}",
        &["Phyrexian", "Construct"],
        3,
        2,
    )
    .also_type(Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            draw_for(1, PlayerRef::EachPlayer),
        )
        .with_text("At the beginning of your upkeep, each player draws a card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::Opponent, None),
            vec![],
            lose(1, PlayerRef::Triggering),
        )
        .with_text("Whenever an opponent draws a card, that player loses 1 life."),
    )
}

fn draw_for(n: i32, player: PlayerRef) -> Effect {
    Effect::DrawCards {
        player,
        count: Amount::Fixed(n),
    }
}
