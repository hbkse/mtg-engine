use crate::ids::ILLUSIONISTS_BRACERS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Illusionist's Bracers: Whenever an ability of equipped creature is activated, if it isn't a mana ability, copy that ability. You may choose new targets for the copy.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(ILLUSIONISTS_BRACERS, "Illusionist's Bracers", "{2}", "{3}")
        .with_ability(
            // Rule 605.1a: mana abilities don't trigger it (no activation
            // event).
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::AbilityActivated)
                        .by(Who::Any)
                        .with(EventPredicate::Source(ObjectFilter::attached())),
                ),
                vec![],
                Effect::CopyAbility { target: Objects::TriggeringOther },
            )
            .with_text("Whenever an ability of equipped creature is activated, if it isn't a mana ability, copy that ability. You may choose new targets for the copy."),
        )
}
