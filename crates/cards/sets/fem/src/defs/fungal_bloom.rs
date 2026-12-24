use crate::helpers::*;
use crate::ids::FUNGAL_BLOOM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fungal Bloom: {G}{G}: Put a spore counter on target Fungus.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FUNGAL_BLOOM, "Fungal Bloom", "{G}{G}").with_ability(
        Ability::activated(
            vec![mana("{G}{G}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Fungus"),
            )],
            put_counters(Objects::Target(0), named("spore"), 1),
        )
        .with_text("{G}{G}: Put a spore counter on target Fungus."),
    )
}
