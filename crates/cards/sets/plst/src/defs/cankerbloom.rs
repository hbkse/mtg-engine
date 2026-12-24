use crate::helpers::*;
use crate::ids::CANKERBLOOM;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, SpellMode};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cankerbloom: {1}, Sacrifice this creature: Choose one —
// • Destroy target artifact.
// • Destroy target enchantment.
// • Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CANKERBLOOM,
        "Cankerbloom",
        "{1}{G}",
        &["Phyrexian", "Fungus"],
        3,
        2,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            modes: vec![
                SpellMode::new(
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().with_type(CardType::Artifact),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
                SpellMode::new(
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().with_type(CardType::Enchantment),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
                SpellMode::new(vec![], Effect::Proliferate),
            ],
            ..ActivatedAbility::new(
                vec![mana("{1}"), Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![]),
            )
        })
        .with_text("{1}, Sacrifice this creature: Choose one —"),
    )
}
