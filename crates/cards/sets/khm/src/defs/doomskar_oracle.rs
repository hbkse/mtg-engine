use crate::ids::DOOMSKAR_ORACLE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Doomskar Oracle: Whenever you cast your second spell each turn, you gain 2 life.
// Foretell {W}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOOMSKAR_ORACLE,
        "Doomskar Oracle",
        "{2}{W}",
        &["Human", "Cleric"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            Effect::gain_life(2),
        )
        .with_text("Whenever you cast your second spell each turn, you gain 2 life."),
    )
    .with_ability(Ability::foretell("{W}"))
}
