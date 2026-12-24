use crate::ids::ESCAPED_NULL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Escaped Null: Lifelink
// Whenever this creature blocks or becomes blocked, it gets +5/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ESCAPED_NULL,
        "Escaped Null",
        "{3}{B}",
        &["Zombie", "Berserker"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Lifelink])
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
            Effect::pump_self(5, 0),
        )
        .with_text(
            "Whenever this creature blocks or becomes blocked, it gets +5/+0 until end of turn.",
        ),
    )
}
