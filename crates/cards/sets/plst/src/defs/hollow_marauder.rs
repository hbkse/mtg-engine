use crate::helpers::*;
use crate::ids::HOLLOW_MARAUDER;
use mtg_engine_core::ability::Who;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Hollow Marauder: This spell costs {1} less to cast for each creature card in your graveyard.
// Flying
// When this creature enters, any number of target opponents each discard a card. For each of those opponents who didn't discard a card with mana value 4 or greater, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOLLOW_MARAUDER,
        "Hollow Marauder",
        "{6}{B}",
        &["Specter", "Rogue"],
        4,
        2,
    )
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: Some(creature_card_in_your_graveyard()),
        condition: None,
    })
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent().any_number()],
            Effect::seq(vec![
                discard_for(1, PlayerRef::EachTargetPlayer),
                // Rule 608.2h: one card for each of those opponents who
                // didn't discard a card with mana value 4 or greater.
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::CountPlayers {
                        players: PlayerRef::EachTargetPlayer,
                        condition: Box::new(Condition::Not(Box::new(Condition::Happened {
                            event: EventFilter::discarded(Who::Any)
                                .object(ObjectFilter::in_zone(FilterZone::Any).min_mana_value(4))
                                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                            window: Window::ThisResolution,
                        }))),
                    },
                },
            ]),
        )
        .with_text("When this creature enters, any number of target opponents each discard a card. For each of those opponents who didn't discard a card with mana value 4 or greater, draw a card."),
    )
}
