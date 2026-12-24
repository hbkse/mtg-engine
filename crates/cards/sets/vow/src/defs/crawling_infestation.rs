use crate::helpers::*;
use crate::ids::CRAWLING_INFESTATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Crawling Infestation: At the beginning of your upkeep, you may mill two cards. (You may put the top two cards of your library into your graveyard.)
// Whenever one or more creature cards are put into your graveyard from anywhere during your turn, create a 1/1 green Insect creature token. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CRAWLING_INFESTATION, "Crawling Infestation", "{2}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(2),
                    }),
                },
            )
            .with_text("At the beginning of your upkeep, you may mill two cards."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::While {
                    trigger: Box::new(Trigger::OneOrMore(
                        EventFilter::new(EventKind::ZoneChange)
                            .to(FilterZone::Graveyard)
                            .object(
                                ObjectFilter::card_in_graveyard()
                                    .represented_by_card()
                                    .you_own()
                                    .with_type(CardType::Creature),
                            ),
                    )),
                    condition: Condition::YourTurn,
                },
                vec![],
                Effect::create_tokens(token("vow", token_ids::INSECT_1_1_GREEN), 1),
            )
            .triggers_only_once_each_turn()
            .with_text("Whenever one or more creature cards are put into your graveyard from anywhere during your turn, create a 1/1 green Insect creature token. This ability triggers only once each turn."),
        )
}
