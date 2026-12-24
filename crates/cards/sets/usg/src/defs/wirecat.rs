use crate::helpers::*;
use crate::ids::WIRECAT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Wirecat: This creature can't attack or block if an enchantment is on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WIRECAT, "Wirecat", "{4}", &["Cat"], 4, 3)
        .also_type(CardType::Artifact)
        .with_ability(Ability::as_long_as(
            one_exists(ObjectFilter::permanent().with_type(CardType::Enchantment)),
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantAttackOrBlock,
            },
        ))
}
