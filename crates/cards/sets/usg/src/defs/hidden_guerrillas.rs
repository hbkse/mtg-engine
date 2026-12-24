use crate::helpers::*;
use crate::ids::HIDDEN_GUERRILLAS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Hidden Guerrillas: When an opponent casts an artifact spell, if this permanent is an enchantment, it becomes a 5/3 Soldier creature with trample.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HIDDEN_GUERRILLAS, "Hidden Guerrillas", "{G}")
.with_ability(wakes(Trigger::casts(Who::Opponent, ObjectFilter::spell().with_type(CardType::Artifact)), becomes_creature(5, 3, &["Soldier"], vec![Ability::Keyword(Keyword::Trample)]), "When an opponent casts an artifact spell, if this permanent is an enchantment, it becomes a 5/3 Soldier creature with trample."))
}
