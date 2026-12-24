use crate::helpers::*;
use crate::ids::CRAWLING_SENSATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Crawling Sensation: At the beginning of your upkeep, you may mill two cards. (You may put the top two cards of your library into your graveyard.)
// Whenever one or more land cards are put into your graveyard from anywhere for the first time each turn, create a 1/1 green Insect creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CRAWLING_SENSATION, "Crawling Sensation", "{2}{G}")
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
        // Rule 603.2c: once for the lands put into the graveyard together.
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::ZoneChange)
                        .to(FilterZone::Graveyard)
                        .object(
                            ObjectFilter::in_zone(FilterZone::Any)
                                .represented_by_card()
                                .with_type(CardType::Land)
                                .you_own(),
                        )
                        .nth(1),
                ),
                vec![],
                Effect::create_tokens(token("soi", token_ids::INSECT_1_1_GREEN), 1),
            )
            .with_text("Whenever one or more land cards are put into your graveyard from anywhere for the first time each turn, create a 1/1 green Insect creature token."),
        )
}
