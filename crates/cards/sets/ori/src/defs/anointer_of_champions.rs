use crate::ids::ANOINTER_OF_CHAMPIONS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Anointer of Champions: {T}: Target attacking creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANOINTER_OF_CHAMPIONS,
        "Anointer of Champions",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::pump(0, 1, 1),
        )
        .with_text("{T}: Target attacking creature gets +1/+1 until end of turn."),
    )
}
