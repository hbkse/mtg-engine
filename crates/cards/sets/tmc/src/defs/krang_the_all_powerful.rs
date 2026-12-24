use crate::ids::KRANG_THE_ALL_POWERFUL;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Krang, the All-Powerful: If a player drawing a card causes a triggered ability of a permanent you control to trigger, that ability triggers an additional time.
// Whenever a player draws their second card each turn, put a +1/+1 counter on Krang.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRANG_THE_ALL_POWERFUL,
        "Krang, the All-Powerful",
        "{4}{U}",
        &["Utrom", "Robot"],
        3,
        3,
    )
    .legendary()
    .also_type(CardType::Artifact)
    // Rule 603.2d.
    .with_ability(Ability::Static(
        StaticAbility::triggers_additional_time_caused_by(
            ObjectFilter::permanent().you_control(),
            EventFilter::new(EventKind::Drew),
        ),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::Any, Some(2)),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text(
            "Whenever a player draws their second card each turn, put a +1/+1 counter on Krang.",
        ),
    )
}
