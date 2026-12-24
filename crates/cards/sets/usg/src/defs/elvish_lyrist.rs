use crate::helpers::*;
use crate::ids::ELVISH_LYRIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Enchantment};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elvish Lyrist: {G}, {T}, Sacrifice this creature: Destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELVISH_LYRIST, "Elvish Lyrist", "{G}", &["Elf"], 1, 1).with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{G}, {T}, Sacrifice this creature: Destroy target enchantment."),
    )
}
