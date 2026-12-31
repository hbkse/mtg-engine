use crate::ids::TOWER_OF_COIREALL;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tower of Coireall: {T}: Target creature can't be blocked by Walls this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TOWER_OF_COIREALL, "Tower of Coireall", "{2}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::restrict(
                Objects::Target(0),
                Restriction::CantBeBlockedBy(ObjectFilter::permanent().subtype("Wall")),
            ),
        )
        .with_text("{T}: Target creature can't be blocked by Walls this turn."),
    )
}
