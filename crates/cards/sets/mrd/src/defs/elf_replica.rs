use crate::helpers::*;
use crate::ids::ELF_REPLICA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Elf Replica: {1}{G}, Sacrifice this creature: Destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELF_REPLICA, "Elf Replica", "{3}", &["Elf"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{1}{G}"), Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Enchantment),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{1}{G}, Sacrifice this creature: Destroy target enchantment."),
        )
}
