use crate::helpers::*;
use crate::ids::FESTIVAL_CRASHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Festival Crasher: Whenever you cast an instant or sorcery spell, this creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FESTIVAL_CRASHER,
        "Festival Crasher",
        "{1}{R}",
        &["Devil"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![],
            Effect::pump_self(2, 0),
        )
        .with_text("Whenever you cast an instant or sorcery spell, this creature gets +2/+0 until end of turn."),
    )
}
