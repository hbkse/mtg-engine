use crate::ids::CHUB_TOAD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Chub Toad: Whenever this creature blocks or becomes blocked, it gets +2/+2 until end of turn.
// Rules 509.3a / 509.3c: once however many creatures it blocks or is blocked by.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHUB_TOAD, "Chub Toad", "{2}{G}", &["Frog"], 1, 1).with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    by: None,
                },
            ]),
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text(
            "Whenever this creature blocks or becomes blocked, it gets +2/+2 until end of turn.",
        ),
    )
}
