use crate::helpers::*;
use crate::ids::NULLMAGE_SHEPHERD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nullmage Shepherd: Tap four untapped creatures you control: Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NULLMAGE_SHEPHERD,
        "Nullmage Shepherd",
        "{3}{G}",
        &["Elf", "Shaman"],
        2,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(creatures_you_control().tapped(false), 4)],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text(
            "Tap four untapped creatures you control: Destroy target artifact or enchantment.",
        ),
    )
}
