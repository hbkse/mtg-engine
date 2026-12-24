use crate::helpers::*;
use crate::ids::VEIL_OF_BIRDS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Veil of Birds: When an opponent casts a spell, if this permanent is an enchantment, it becomes a 1/1 Bird creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VEIL_OF_BIRDS, "Veil of Birds", "{U}")
.with_ability(wakes(Trigger::casts(Who::Opponent, ObjectFilter::spell()), becomes_creature(1, 1, &["Bird"], vec![Ability::Keyword(Keyword::Flying)]), "When an opponent casts a spell, if this permanent is an enchantment, it becomes a 1/1 Bird creature with flying."))
}
