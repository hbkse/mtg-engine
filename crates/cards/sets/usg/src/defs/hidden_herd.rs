use crate::helpers::*;
use crate::ids::HIDDEN_HERD;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::target::ObjectFilter;

// Hidden Herd: When an opponent plays a nonbasic land, if this permanent is an enchantment, it becomes a 3/3 Beast creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HIDDEN_HERD, "Hidden Herd", "{G}")
.with_ability(wakes(plays_land(Who::Opponent, ObjectFilter::permanent().with_type(CardType::Land).not_supertype(Supertype::Basic)), becomes_creature(3, 3, &["Beast"], vec![]), "When an opponent plays a nonbasic land, if this permanent is an enchantment, it becomes a 3/3 Beast creature."))
}
