use crate::helpers::*;
use crate::ids::LURKING_SKIRGE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Lurking Skirge: When a creature is put into an opponent's graveyard from the battlefield, if this permanent is an enchantment, it becomes a 3/2 Phyrexian Imp creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LURKING_SKIRGE, "Lurking Skirge", "{1}{B}")
.with_ability(wakes(Trigger::dies(ObjectFilter::creature().owned_by(ControllerFilter::Opponent)), becomes_creature(3, 2, &["Phyrexian", "Imp"], vec![Ability::Keyword(Keyword::Flying)]), "When a creature is put into an opponent's graveyard from the battlefield, if this permanent is an enchantment, it becomes a 3/2 Phyrexian Imp creature with flying."))
}
