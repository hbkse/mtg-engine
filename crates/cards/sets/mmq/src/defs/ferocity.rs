use crate::helpers::*;
use crate::ids::FEROCITY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Ferocity: Enchant creature
// Whenever enchanted creature blocks or becomes blocked, you may put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::aura(FEROCITY, "Ferocity", "{1}{G}", ObjectFilter::creature()).with_ability(
        // Rules 509.3a / 509.3c: once however many creatures it blocks or is
        // blocked by.
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::Blocks {
                    what: ObjectFilter::attached(),
                    each_creature: false,
                    blocked: None,
                },
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached(),
                    each_creature: false,
                    by: None,
                },
            ]),
            vec![],
            Effect::Optional {
                // Rule 608.2k: the creature that blocked or was blocked,
                // even once this enchants another or none.
                effect: Box::new(plus_one_counter(Objects::Triggering)),
            },
        )
        .with_text("Whenever enchanted creature blocks or becomes blocked, you may put a +1/+1 counter on it."),
    )
}
