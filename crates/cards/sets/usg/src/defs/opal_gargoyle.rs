use crate::helpers::*;
use crate::ids::OPAL_GARGOYLE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Opal Gargoyle: When an opponent casts a creature spell, if this permanent is an enchantment, it becomes a 2/2 Gargoyle creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OPAL_GARGOYLE, "Opal Gargoyle", "{1}{W}")
.with_ability(wakes(Trigger::casts(Who::Opponent, ObjectFilter::spell().with_type(CardType::Creature)), becomes_creature(2, 2, &["Gargoyle"], vec![Ability::Keyword(Keyword::Flying)]), "When an opponent casts a creature spell, if this permanent is an enchantment, it becomes a 2/2 Gargoyle creature with flying."))
}
