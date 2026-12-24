use crate::ids::SULU_SPACE_SWASHBUCKLER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Sulu, Space Swashbuckler: First strike
// Whenever Sulu becomes tapped, if an Equipment or Spacecraft entered the battlefield under your control this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SULU_SPACE_SWASHBUCKLER,
        "Sulu, Space Swashbuckler",
        "{1}{W}",
        &["Human", "Pilot"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered_if(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            // Rule 110.2: under your control as it entered.
            Condition::happened_this_turn(
                EventFilter::enters(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::permanent().subtype("Equipment"),
                    ObjectFilter::permanent().subtype("Spacecraft"),
                ]))
                .by(Who::You),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever Sulu becomes tapped, if an Equipment or Spacecraft entered the battlefield under your control this turn, draw a card."),
    )
}
