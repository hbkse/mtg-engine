use crate::helpers::*;
use crate::ids::VIRIDIAN_ZEALOT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Viridian Zealot: {1}{G}, Sacrifice this creature: Destroy target artifact or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIRIDIAN_ZEALOT,
        "Viridian Zealot",
        "{G}{G}",
        &["Elf", "Warrior"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}"), Cost::SacrificeThis],
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{1}{G}, Sacrifice this creature: Destroy target artifact or enchantment."),
    )
}
