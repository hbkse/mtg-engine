use crate::helpers::*;
use crate::ids::CAPASHEN_UNICORN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Capashen Unicorn: {1}{W}, {T}, Sacrifice this creature: Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAPASHEN_UNICORN,
        "Capashen Unicorn",
        "{1}{W}",
        &["Unicorn"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{1}{W}, {T}, Sacrifice this creature: Destroy target artifact or enchantment."),
    )
}
