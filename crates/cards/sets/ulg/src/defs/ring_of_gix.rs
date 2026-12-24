use crate::helpers::*;
use crate::ids::RING_OF_GIX;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ring of Gix: Echo {3} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// {1}, {T}: Tap target artifact, creature, or land.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RING_OF_GIX, "Ring of Gix", "{3}")
        .with_ability(Ability::echo("{3}"))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
                    CardType::Artifact,
                    CardType::Creature,
                    CardType::Land,
                ]))],
                Effect::Tap(Objects::Target(0)),
            )
            .with_text("{1}, {T}: Tap target artifact, creature, or land."),
        )
}
