use crate::ids::YOUTHFUL_VALKYRIE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Youthful Valkyrie: Flying. Whenever another Angel you control enters, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YOUTHFUL_VALKYRIE,
        "Youthful Valkyrie",
        "{1}{W}",
        &["Angel"],
        1,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .you_control()
                    .subtype("Angel")
                    .other(),
            ),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text(
            "Whenever another Angel you control enters, put a +1/+1 counter on this creature.",
        ),
    )
}
