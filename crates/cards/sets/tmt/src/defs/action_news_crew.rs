use crate::helpers::*;
use crate::ids::ACTION_NEWS_CREW;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Action News Crew: Vigilance
// Channel — {6}, Discard this card: Put a +1/+1 counter on each creature you control. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ACTION_NEWS_CREW,
        "Action News Crew",
        "{1}{W}",
        &["Human", "Citizen"],
        2,
        2,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::activated(
            vec![mana("{6}"), Cost::DiscardThis],
            vec![],
            Effect::seq(vec![
                put_counters(
                    Objects::Matching(creatures_you_control()),
                    CounterKind::PlusOnePlusOne,
                    1,
                ),
                Effect::draw(1),
            ]),
        )
        .with_text("Channel — {6}, Discard this card: Put a +1/+1 counter on each creature you control. Draw a card."),
    )
}
