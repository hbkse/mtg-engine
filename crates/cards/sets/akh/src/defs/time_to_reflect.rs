use crate::ids::TIME_TO_REFLECT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Exile target creature that blocked or was blocked by a Zombie this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TIME_TO_REFLECT, "Time to Reflect", "{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature()
                .blocked_or_blocked_by_this_turn(ObjectFilter::creature().subtype("Zombie")),
        )],
        Effect::exile(Objects::Target(0)),
    )
}
