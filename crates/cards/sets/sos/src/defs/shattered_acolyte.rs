use crate::helpers::*;
use crate::ids::SHATTERED_ACOLYTE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shattered Acolyte: Lifelink
// {1}, Sacrifice this creature: Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHATTERED_ACOLYTE,
        "Shattered Acolyte",
        "{1}{W}",
        &["Dwarf", "Warlock"],
        2,
        2,
    )
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[Artifact, Enchantment]),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{1}, Sacrifice this creature: Destroy target artifact or enchantment."),
    )
}
