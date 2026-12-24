use crate::ids::HIRED_GIANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Hired Giant: When this creature enters, each other player may search their library for a land card and put that card onto the battlefield. Then each player who searched their library this way shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HIRED_GIANT, "Hired Giant", "{3}{R}", &["Giant"], 4, 4)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                // A search declined doesn't shuffle.
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(Effect::search_library(
                            ObjectFilter::card_in_library().with_type(CardType::Land),
                            1,
                            CardDestination::Battlefield,
                        )),
                    }),
                },
            )
            .with_text("When this creature enters, each other player may search their library for a land card and put that card onto the battlefield. Then each player who searched their library this way shuffles."),
        )
}
