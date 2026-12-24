use crate::helpers::*;
use crate::ids::RAGGED_PLAYMATE;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ragged Playmate: {1}, {T}: Target creature with power 2 or less can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAGGED_PLAYMATE, "Ragged Playmate", "{1}{R}", &["Toy"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::creature().max_power(2))],
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            )
            .with_text(
                "{1}, {T}: Target creature with power 2 or less can't be blocked this turn.",
            ),
        )
}
