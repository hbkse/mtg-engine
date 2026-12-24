use crate::helpers::*;
use crate::ids::NANTUKO_CALMER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nantuko Calmer: {G}, {T}, Sacrifice this creature: Destroy target enchantment.
// Threshold — This creature gets +1/+1 as long as there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NANTUKO_CALMER,
        "Nantuko Calmer",
        "{2}{G}{G}",
        &["Insect", "Druid"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{G}, {T}, Sacrifice this creature: Destroy target enchantment."),
    )
    .with_ability(threshold_pump(1, 1))
}
