use crate::helpers::*;
use crate::ids::BARBARIAN_RIFTCUTTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Barbarian Riftcutter: {R}, Sacrifice this creature: Destroy target land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARBARIAN_RIFTCUTTER,
        "Barbarian Riftcutter",
        "{4}{R}",
        &["Human", "Barbarian"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{R}, Sacrifice this creature: Destroy target land."),
    )
}
