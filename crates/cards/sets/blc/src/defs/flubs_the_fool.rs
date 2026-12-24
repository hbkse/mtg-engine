use crate::helpers::*;
use crate::ids::FLUBS_THE_FOOL;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Flubs, the Fool: You may play an additional land on each of your turns.
// Whenever you play a land or cast a spell, draw a card if you have no cards in hand. Otherwise, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLUBS_THE_FOOL,
        "Flubs, the Fool",
        "{G}{U}{R}",
        &["Frog", "Scout"],
        0,
        5,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::AdditionalLand))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::On(EventFilter::new(EventKind::LandPlayed).by(Who::You)),
                Trigger::casts(Who::You, ObjectFilter::spell()),
            ]),
            vec![],
            // The hand is looked at only as it resolves.
            Effect::if_else(cards_in_hand_at_least(1), discard(1), Effect::draw(1)),
        )
        .with_text("Whenever you play a land or cast a spell, draw a card if you have no cards in hand. Otherwise, discard a card."),
    )
}
