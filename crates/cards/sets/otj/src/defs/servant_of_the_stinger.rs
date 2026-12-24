use crate::helpers::*;
use crate::ids::SERVANT_OF_THE_STINGER;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Servant of the Stinger: Deathtouch
// Whenever this creature deals combat damage to a player, if you've committed a crime this turn, you may sacrifice this creature. If you do, search your library for a card, put it into your hand, then shuffle. (Targeting opponents, anything they control, and/or cards in their graveyards is a crime.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERVANT_OF_THE_STINGER,
        "Servant of the Stinger",
        "{1}{B}",
        &["Human", "Warlock"],
        1,
        3,
    )
    .with_keywords(&[Deathtouch])
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::this_deals_combat_damage_to_player(),
            committed_crime_this_turn(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::attached_self(),
                },
                then: Some(Box::new(Effect::search_library(
                    ObjectFilter::card_in_library(),
                    1,
                    CardDestination::Hand,
                ))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, if you've committed a crime this turn, you may sacrifice this creature. If you do, search your library for a card, put it into your hand, then shuffle."),
    )
}
