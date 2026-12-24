use crate::ids::SOLEMNITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{StaticAbility, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Solemnity: Players can't get counters.
// Counters can't be put on artifacts, creatures, enchantments, or lands.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SOLEMNITY, "Solemnity", "{2}{W}")
        .with_ability(Ability::Static(StaticAbility::cant_get_counters(
            Who::Any,
            None,
        )))
        .with_ability(Ability::Static(StaticAbility::cant_have_counters(
            ObjectFilter::permanent().any_type(&[
                CardType::Artifact,
                CardType::Creature,
                CardType::Enchantment,
                CardType::Land,
            ]),
            None,
        )))
}
