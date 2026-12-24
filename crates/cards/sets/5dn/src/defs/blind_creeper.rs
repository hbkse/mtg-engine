use crate::ids::BLIND_CREEPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Blind Creeper: Whenever a player casts a spell, this creature gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLIND_CREEPER,
        "Blind Creeper",
        "{1}{B}",
        &["Zombie", "Beast"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell()),
            vec![],
            Effect::pump_self(-1, -1),
        )
        .with_text("Whenever a player casts a spell, this creature gets -1/-1 until end of turn."),
    )
}
