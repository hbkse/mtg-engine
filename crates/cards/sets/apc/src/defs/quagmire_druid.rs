use crate::helpers::*;
use crate::ids::QUAGMIRE_DRUID;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Enchantment};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Quagmire Druid: {G}, {T}, Sacrifice a creature: Destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUAGMIRE_DRUID,
        "Quagmire Druid",
        "{2}{B}",
        &["Zombie", "Druid"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{G}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::creature()),
            ],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{G}, {T}, Sacrifice a creature: Destroy target enchantment."),
    )
}
