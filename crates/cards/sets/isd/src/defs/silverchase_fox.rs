use crate::helpers::*;
use crate::ids::SILVERCHASE_FOX;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Silverchase Fox: {1}{W}, Sacrifice this creature: Exile target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SILVERCHASE_FOX, "Silverchase Fox", "{1}{W}", &["Fox"], 2, 2)
        .with_ability(
            Ability::activated(
                vec![mana("{1}{W}"), Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Enchantment),
                )],
                Effect::exile(Objects::Target(0)),
            )
            .with_text("{1}{W}, Sacrifice this creature: Exile target enchantment."),
        )
}
