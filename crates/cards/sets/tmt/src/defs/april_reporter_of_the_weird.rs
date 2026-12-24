use crate::helpers::*;
use crate::ids::APRIL_REPORTER_OF_THE_WEIRD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// April, Reporter of the Weird: Whenever April deals combat damage to a player, draw that many cards, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        APRIL_REPORTER_OF_THE_WEIRD,
        "April, Reporter of the Weird",
        "{2}{U}",
        &["Human", "Detective"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::EventAmount,
                },
                discard(1),
            ]),
        )
        .with_text("Whenever April deals combat damage to a player, draw that many cards, then discard a card."),
    )
}
