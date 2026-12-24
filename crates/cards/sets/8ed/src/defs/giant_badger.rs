use crate::ids::GIANT_BADGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Giant Badger: Whenever this creature blocks, it gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GIANT_BADGER, "Giant Badger", "{1}{G}{G}", &["Badger"], 2, 2)
        .with_ability(
            Ability::triggered(
                // Rule 509.3a: once, however many creatures it blocks.
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
                vec![],
                Effect::pump_self(2, 2),
            )
            .with_text("Whenever this creature blocks, it gets +2/+2 until end of turn."),
        )
}
