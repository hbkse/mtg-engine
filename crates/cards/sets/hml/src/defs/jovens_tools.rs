use crate::helpers::*;
use crate::ids::JOVENS_TOOLS;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Joven's Tools: {4}, {T}: Target creature can't be blocked this turn except by Walls.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JOVENS_TOOLS, "Joven's Tools", "{6}").with_ability(
        Ability::activated(
            vec![mana("{4}"), Cost::Tap],
            vec![TargetSpec::creature()],
            // Rule 509.1b.
            Effect::restrict(
                Objects::Target(0),
                Restriction::CantBeBlockedBy(ObjectFilter::creature().not_subtype("Wall")),
            ),
        )
        .with_text("{4}, {T}: Target creature can't be blocked this turn except by Walls."),
    )
}
