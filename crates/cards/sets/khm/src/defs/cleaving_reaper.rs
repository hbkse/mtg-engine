use crate::helpers::*;
use crate::ids::CLEAVING_REAPER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Cleaving Reaper: Flying, trample
// Pay 3 life: Return this card from your graveyard to your hand. Activate only if you had an Angel or Berserker enter the battlefield under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLEAVING_REAPER,
        "Cleaving Reaper",
        "{3}{B}{B}",
        &["Angel", "Berserker"],
        5,
        3,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Trample])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            from_graveyard: true,
            condition: Some(Condition::happened_this_turn(EventFilter::enters(
                creatures_you_control().any_of(vec![
                    ObjectFilter::permanent().subtype("Angel"),
                    ObjectFilter::permanent().subtype("Berserker"),
                ]),
            ))),
            ..ActivatedAbility::new(
                vec![Cost::PayLife(3)],
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
        })
        .with_text("Pay 3 life: Return this card from your graveyard to your hand. Activate only if you had an Angel or Berserker enter the battlefield under your control this turn."),
    )
}
