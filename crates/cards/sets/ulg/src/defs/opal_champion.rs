use crate::helpers::*;
use crate::ids::OPAL_CHAMPION;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Opal Champion: When an opponent casts a creature spell, if this permanent is an enchantment, it becomes a 3/3 Knight creature with first strike.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OPAL_CHAMPION, "Opal Champion", "{2}{W}")
.with_ability(wakes(Trigger::casts(Who::Opponent, ObjectFilter::spell().with_type(CardType::Creature)), becomes_creature(3, 3, &["Knight"], vec![Ability::Keyword(Keyword::FirstStrike)]), "When an opponent casts a creature spell, if this permanent is an enchantment, it becomes a 3/3 Knight creature with first strike."))
}
