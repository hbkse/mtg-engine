use crate::ids::BRUSHWAGG;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Brushwagg: Whenever this creature blocks or becomes blocked, it gets -2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRUSHWAGG, "Brushwagg", "{1}{G}{G}", &["Brushwagg"], 3, 2)
        .with_ability(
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
            Effect::pump_self(-2, 2),
        )
        .with_text(
            "Whenever this creature blocks or becomes blocked, it gets -2/+2 until end of turn.",
        ),
    )
}
