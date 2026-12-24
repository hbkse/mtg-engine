use crate::helpers::*;
use crate::ids::OPAL_ARCHANGEL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Opal Archangel: When an opponent casts a creature spell, if this permanent is an enchantment, it becomes a 5/5 Angel creature with flying and vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(OPAL_ARCHANGEL, "Opal Archangel", "{4}{W}")
.with_ability(wakes(Trigger::casts(Who::Opponent, ObjectFilter::spell().with_type(CardType::Creature)), becomes_creature(5, 5, &["Angel"], vec![Ability::Keyword(Keyword::Flying), Ability::Keyword(Keyword::Vigilance)]), "When an opponent casts a creature spell, if this permanent is an enchantment, it becomes a 5/5 Angel creature with flying and vigilance."))
}
