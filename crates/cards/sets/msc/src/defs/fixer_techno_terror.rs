use crate::ids::FIXER_TECHNO_TERROR;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Fixer, Techno Terror: {T}, Pay 2 life: Draw a card. Activate only if an artifact entered the battlefield under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIXER_TECHNO_TERROR,
        "Fixer, Techno Terror",
        "{1}{B}",
        &["Human", "Artificer", "Villain"],
        2,
        1,
    )
    .legendary()
    .with_ability(
        Ability::Activated(ActivatedAbility {
            // Rule 110.2: under your control as it entered.
            condition: Some(Condition::happened_this_turn(
                EventFilter::enters(ObjectFilter::permanent().with_type(CardType::Artifact))
                    .by(Who::You),
            )),
            ..ActivatedAbility::new(vec![Cost::Tap, Cost::PayLife(2)], vec![], Effect::draw(1))
        })
        .with_text("{T}, Pay 2 life: Draw a card. Activate only if an artifact entered the battlefield under your control this turn."),
    )
}
