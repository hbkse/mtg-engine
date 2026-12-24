use crate::ids::SUSTAINER_OF_THE_REALM;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Sustainer of the Realm: Flying
// Whenever this creature blocks, it gets +0/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUSTAINER_OF_THE_REALM,
        "Sustainer of the Realm",
        "{2}{W}{W}",
        &["Angel"],
        2,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            // Rule 509.3a: once, however many creatures it blocks.
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                blocked: None,
            },
            vec![],
            Effect::pump_self(0, 2),
        )
        .with_text("Whenever this creature blocks, it gets +0/+2 until end of turn."),
    )
}
