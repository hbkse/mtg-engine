use crate::helpers::*;
use crate::ids::PERNICIOUS_DEED;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Pernicious Deed: {X}, Sacrifice this enchantment: Destroy each artifact, creature, and enchantment with mana value X or less.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PERNICIOUS_DEED, "Pernicious Deed", "{1}{B}{G}").with_ability(
        Ability::activated(
            vec![mana("{X}"), Cost::SacrificeThis],
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent()
                    .any_type(&[
                        CardType::Artifact,
                        CardType::Creature,
                        CardType::Enchantment,
                    ])
                    .max_mana_value_amount(Amount::X),
            )),
        )
        .with_text("{X}, Sacrifice this enchantment: Destroy each artifact, creature, and enchantment with mana value X or less."),
    )
}
