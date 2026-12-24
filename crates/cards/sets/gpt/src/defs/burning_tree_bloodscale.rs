use crate::helpers::*;
use crate::ids::BURNING_TREE_BLOODSCALE;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Burning-Tree Bloodscale: Bloodthirst 1 (If an opponent was dealt damage this turn, this creature enters with a +1/+1 counter on it.)
// {2}{R}: Target creature can't block this creature this turn.
// {2}{G}: Target creature blocks this creature this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BURNING_TREE_BLOODSCALE,
        "Burning-Tree Bloodscale",
        "{2}{R}{G}",
        &["Lizard", "Berserker"],
        2,
        2,
    )
    .with_ability(Ability::bloodthirst(1))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}")],
            vec![TargetSpec::creature()],
            // The filter is judged with this creature as "this".
            Effect::restrict(
                Objects::Target(0),
                Restriction::CantBlockCreatures(ObjectFilter::attached_self()),
            ),
        )
        .with_text("{2}{R}: Target creature can't block this creature this turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}")],
            vec![TargetSpec::creature()],
            Effect::must_block(Objects::Target(0), Objects::This),
        )
        .with_text("{2}{G}: Target creature blocks this creature this turn if able."),
    )
}
