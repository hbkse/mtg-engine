use crate::helpers::*;
use crate::ids::HIDDEN_SPIDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Hidden Spider: When an opponent casts a creature spell with flying, if this permanent is an enchantment, it becomes a 3/5 Spider creature with reach. (It can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HIDDEN_SPIDER, "Hidden Spider", "{G}")
.with_ability(wakes(Trigger::casts(Who::Opponent, ObjectFilter::spell().with_type(CardType::Creature).with_keyword(Keyword::Flying)), becomes_creature(3, 5, &["Spider"], vec![Ability::Keyword(Keyword::Reach)]), "When an opponent casts a creature spell with flying, if this permanent is an enchantment, it becomes a 3/5 Spider creature with reach."))
}
