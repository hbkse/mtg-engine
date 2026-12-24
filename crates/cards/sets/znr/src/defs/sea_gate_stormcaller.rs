use crate::helpers::*;
use crate::ids::SEA_GATE_STORMCALLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;

// Sea Gate Stormcaller: Kicker {4}{U}
// When this creature enters, copy the next instant or sorcery spell with mana value 2 or less you cast this turn when you cast it. If this creature was kicked, copy that spell twice instead. You may choose new targets for the copies.
pub fn card() -> CardDefinition {
    let copy = |n: i32| {
        Effect::delayed(
            DelayedAt::YouNextCast(instant_or_sorcery_spell().max_mana_value(2)),
            Effect::copy_spell(Objects::Triggering).times(n),
        )
        .this_turn()
    };
    CardDefinition::creature(
        SEA_GATE_STORMCALLER,
        "Sea Gate Stormcaller",
        "{1}{U}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_ability(Ability::kicker("{4}{U}"))
    .with_ability(
        Ability::when_enters(Effect::if_else(
            mtg_engine_core::effect::Condition::Kicked,
            copy(2),
            copy(1),
        ))
        .with_text("When this creature enters, copy the next instant or sorcery spell with mana value 2 or less you cast this turn when you cast it. If this creature was kicked, copy that spell twice instead. You may choose new targets for the copies."),
    )
}
