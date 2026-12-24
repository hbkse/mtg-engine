use crate::helpers::*;
use crate::ids::BULLWHIP;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Bullwhip: {2}, {T}: This artifact deals 1 damage to target creature. That creature attacks this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BULLWHIP, "Bullwhip", "{4}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::damage(1, 0),
                Effect::restrict(Objects::Target(0), Restriction::attacks_this_turn_if_able()),
            ]),
        )
        .with_text("{2}, {T}: This artifact deals 1 damage to target creature. That creature attacks this turn if able."),
    )
}
