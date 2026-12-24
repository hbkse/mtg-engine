use crate::helpers::*;
use crate::ids::GILT_BLADE_PROWLER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::EventFilter;

// Gilt-Blade Prowler: {1}, {T}, Pay 1 life: Draw a card. Activate only if you've discarded a card this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GILT_BLADE_PROWLER, "Gilt-Blade Prowler", "{2}{B}", &["Human", "Rogue"], 2, 3)
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::happened_this_turn(EventFilter::discarded(Who::You))),
                ..ActivatedAbility::new(
                    vec![mana("{1}"), Cost::Tap, Cost::PayLife(1)],
                    vec![],
                    Effect::draw(1),
                )
            })
            .with_text("{1}, {T}, Pay 1 life: Draw a card. Activate only if you've discarded a card this turn."),
        )
}
