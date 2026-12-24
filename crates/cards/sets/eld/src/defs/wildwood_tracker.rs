use crate::helpers::*;
use crate::ids::WILDWOOD_TRACKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Wildwood Tracker: Whenever this creature attacks or blocks, if you control another non-Human creature, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILDWOOD_TRACKER,
        "Wildwood Tracker",
        "{G}",
        &["Elf", "Warrior"],
        1,
        1,
    )
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::AnyOf(vec![
                Trigger::this_attacks(),
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            you_control_one(ObjectFilter::creature().not_subtype("Human").other()),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Whenever this creature attacks or blocks, if you control another non-Human creature, this creature gets +1/+1 until end of turn."),
    )
}
