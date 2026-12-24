use crate::helpers::*;
use crate::ids::HIDDEN_GIBBONS;
use mtg_engine_core::ability::{Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Hidden Gibbons: When an opponent casts an instant spell, if this permanent is an enchantment, it becomes a 4/4 Ape creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HIDDEN_GIBBONS, "Hidden Gibbons", "{G}")
.with_ability(wakes(Trigger::casts(Who::Opponent, ObjectFilter::spell().with_type(CardType::Instant)), becomes_creature(4, 4, &["Ape"], vec![]), "When an opponent casts an instant spell, if this permanent is an enchantment, it becomes a 4/4 Ape creature."))
}
